// SPDX-License-Identifier: GPL-3.0-only
//! The TTW flow (UI-RULES P4, T5, K3, G6): Fallout 3, TTW file, Install and Done, as the design demo has them, on
//! the shell like the setup wizard.
//!
//! Every step is a `raul` command from the registry, shown on the page. The sources come from `raul config list`;
//! the first two steps set the Fallout 3 folder and the TTW file with `raul config set`. The Install step first
//! shows the space and the checks (`raul ttw --dry-run`: the package is read and both game copies are checked,
//! and nothing is written), then runs `raul ttw` as a job: its progress shows with a percentage, it keeps going
//! when the page is left, and Cancel stops it. A failed or cancelled run leaves the Instance as it was; Resume
//! continues a stopped one with `--resume`. Done shows the Mod that was added.

use super::home::Mark;
use super::settings::{Pending, Visits, error_block, read_config, start, waiting};
use super::{Fixture, Page, PageCx, ShellState};
use crate::catalogue::{self as msg, ErrorText};
use crate::icons::Icon;
use crate::picker::{Ask, Reply};
use crate::shell;
use crate::stepper;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState, Outcome};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::load_order::Problem;
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::settings::{Answer, Command, Fetch, Key};
use raul_ui_model::pages::setup::{detect_command, parse_detect};
use raul_ui_model::pages::ttw::{
    DOWNLOAD_URL, Found, PackageInfo, Progress, Redirected, Report, Settling, Sources, State, Step,
    StepNote, check_command, default_downloads, free_bytes_of, install_command, space_command,
};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_model::wizard::Step as FlowStep;
use raul_ui_service::Output;
use raul_ui_service::download;
use raul_ui_service::dto::TtwReport;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

crate::texts!(TEXTS {
    INSTALL_JOB = "Installing Tale of Two Wastelands";
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_READING = "Reading the sources";
    STATE_STEP = "Step {n} of 4";
    STATE_CHECKING = "Checking the sources";
    STATE_INSTALLING = "Installing";
    STATE_INSTALLING_AT = "Installing · {p}%";
    STATE_CANCELLING = "Cancelling";
    STATE_INSTALLED = "Installed";
    STATE_NOT_INSTALLED = "Not installed";
    STEP_FALLOUT3 = "Fallout 3";
    STEP_TTW_FILE = "TTW file";
    STEP_INSTALL = "Install";
    STEP_DONE = "Done";
    NOTE_FOUND = "Found";
    NOTE_NOT_FOUND = "Not found";
    NOTE_WAITING = "Waiting";
    NOTE_RUNNING = "Running";
    NOTE_PERCENT = "{p} %";
    NOTE_FAILED = "Failed";
    NOTE_UP_TO_DATE = "Up to date";
    NO_INSTANCE = "TTW goes into the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    READING = "Reading the sources from the configuration";
    ROW_FALLOUT3 = "Fallout 3";
    ROW_PACKAGE = "TTW installer file";
    NO_FALLOUT3 = "No Fallout 3 folder found";
    NO_PACKAGE = "Not in your Downloads folder";
    FIND_IT = "Find it for me";
    WATCH = "Watch Downloads";
    STOP_WATCH = "Stop watching";
    STATUS_WAITING = "Waiting for the file";
    GET_NOTE = "Download the TTW installer file. The Toolbox picks it up from your Downloads folder when it arrives.";
    FALLOUT3_HELP = "TTW requires Fallout 3 GOTY installed. Steam and GOG copies both work.";
    STATUS_FOUND = "Found";
    STATUS_NOT_FOUND = "Not found";
    STATUS_NOT_SET = "Not set";
    STATUS_LOOKING = "Looking…";
    BROWSE = "Browse…";
    FIND = "Find";
    PATH_HINT = "Type or paste the path";
    USE_FOLDER = "Use this folder";
    FALLOUT3_SAVED = "Fallout 3 folder saved.";
    FINDING = "Looking for the TTW package in your Downloads folder";
    FOUND = "Found the newest TTW package in your Downloads folder:";
    USE_THIS = "Use this file";
    WATCH_ASK = "Found {file}. Use this file?";
    USE = "Use";
    IGNORE = "Ignore";
    NOT_FOUND = "No TTW package in your Downloads folder or in the folders inside it. Download it, then find it again.";
    LOOKED_IN = "Looked in";
    PACKAGE_SAVED = "TTW package saved.";
    REDIRECTED = "{n} files meant for a place outside the Mod, such as the game folder, were put in the folder {folder} inside the Mod instead: the installer never writes outside its destination.";
    TITLE = "Add Tale of Two Wastelands";
    FACT_SPACE = "Space needed";
    FACT_TIME = "Takes about";
    TIME = "Most of an hour";
    FACT_AS = "Lands in";
    ADDED_AS = "Mods, pinned at the top";
    GET_FILE = "Get the file";
    SPACE_TITLE = "Not enough space";
    SPACE_BODY = "Free some space or move the Toolbox storage.";
    DONE_TITLE = "Tale of Two Wastelands is in your mods";
    DONE_BODY = "Switch it on or off per profile in Mods.";
    MINUTES_LEFT = "about {m} min left";
    SPACE_READING = "Checking the free space";
    SPACE_ENOUGH = "{need} GB of {free} GB free";
    SPACE_SHORT = "{need} GB, only {free} GB free";
    SPACE_UNKNOWN = "The free space could not be read. Make sure {need} GB are free.";
    FREE_SPACE = "Free up space…";
    CHANGE_STORAGE = "Change storage";
    REFRESH_FAILED = "The sources could not be read again; what is shown may be out of date.";
    CHECKING = "Checking the files";
    CHECK_AGAIN = "Check again";
    BACK = "Back";
    CLOSE = "Close";
    NEXT_TTW_FILE = "Next: TTW file";
    NEXT_INSTALL = "Next: Install";
    INSTALL = "Install";
    RESUME = "Resume";
    TRY_AGAIN = "Try again";
    CANCEL = "Cancel";
    DONE = "Done";
    PHASE_STARTING = "Starting";
    PHASE_WORKING = "Working";
    PHASE_PACKAGE = "Reading the package";
    PHASE_ASSETS = "Building the files";
    PHASE_ARCHIVES = "Packing the archives";
    PHASE_POST = "Finishing the files";
    PHASE_ADD_MOD = "Adding the Mod to the Instance";
    PROGRESS_OF = "{done} of {total}";
    INSTALLED_STATUS = "TTW installed.";
    UNREADABLE = "The run finished, but what it printed could not be read.";
});

crate::errors!(ERRORS {
    SOURCES_UNREADABLE = (
        "The sources could not be read",
        "Nothing changed. The line below says why."
    );
    CHECK_FAILED = (
        "The checks did not pass",
        "Nothing changed. Fix what the line below names, then check again."
    );
    UNSUPPORTED_PACKAGE = (
        "This version of the Toolbox cannot install this TTW version yet",
        "Nothing changed, and nothing here is yours to fix. Use another TTW package, or wait for a newer Toolbox."
    );
    INSTALL_FAILED = (
        "TTW was not installed",
        "The Instance is as it was. The line below says why."
    );
    INSTALL_CANCELLED = (
        "The install was cancelled",
        "The Instance is as it was. Resume continues where it stopped."
    );
    INSTALL_UNKNOWN = (
        "The install ended without a result",
        "The state of the Instance is not known. Run the Doctor before you try again."
    );
    CANCEL_REFUSED = (
        "Cancel was not taken",
        "The install keeps going. Try again in a moment."
    );
    FALLOUT3_NOT_SAVED = (
        "The Fallout 3 folder was not saved",
        "Nothing changed. The line below says why."
    );
    FALLOUT3_NOT_FOUND = (
        "No Fallout 3 folder was found on this machine",
        "Browse to it, or install Fallout 3 first."
    );
    PACKAGE_NOT_SAVED = (
        "The TTW package was not saved",
        "Nothing changed. The line below says why."
    );
});

/// A watch of the Downloads folder: a thread that polls it once a second and sends the first package that is
/// complete (its size stayed the same for [`SETTLE`]); it ends when `stop` is set or the page drops it.
#[derive(Debug)]
struct Watch {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    found: std::sync::mpsc::Receiver<PackageInfo>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

/// How often the watch looks at the folder.
/// The folder inside the Mod where the installer puts what the package meant for a place outside it.
const REDIRECTED_FOLDER: &str = "_ttwright_game_root";

/// What the copied details say was being done.
const REDIRECTED_DOING: &str = "Installing Tale of Two Wastelands";

const WATCH_EVERY: std::time::Duration = if cfg!(test) {
    std::time::Duration::from_millis(10)
} else {
    std::time::Duration::from_secs(1)
};

/// The TTW flow.
#[derive(Debug, Default)]
pub struct Ttw {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    /// The install's job, for its progress and Cancel.
    install: Option<JobId>,
    /// Where the search for the package looks; the shell's, so a test can point it at a fake Downloads folder.
    downloads: Option<PathBuf>,
    /// The search that runs, with the folder it looks in and what it found.
    search: Option<std::sync::mpsc::Receiver<(PathBuf, Option<PackageInfo>)>>,
    /// The watch of the Downloads folder the user agreed to, if one runs.
    watch: Option<Watch>,
    /// The package the watch found, waiting for Use or Ignore: it is not saved until Use (B36).
    offered: Option<PackageInfo>,
    /// The files the person ignored, so the watch does not offer the same one over and over.
    declined: download::Refused,
    /// When the install started, for the minutes left.
    started: Option<std::time::Instant>,
    /// Why the package found was not saved.
    save_failed: Option<String>,
    /// The package the flow had before the one found was chosen: the wizard's and the sources', put back when the
    /// save is refused or fails.
    unsaved_from: Option<(Option<String>, Option<String>)>,
    /// The path being typed in the Browse field of a step, with the setting it is for.
    edit: Option<(Key, String)>,
    /// The Fallout 3 folder being saved.
    saving_fallout3: Option<String>,
    /// The search for the package (`raul detect`) runs.
    looking_fallout3: bool,
    /// The search for the Fallout 3 folder ended with nothing.
    fallout3_missing: bool,
    /// Why the Fallout 3 folder was not found or not saved.
    fallout3_failed: Option<String>,
    /// Why the sources could not be read again; the flow keeps the ones it has.
    refresh_failed: Option<String>,
    /// The folder the search for the package looks in, kept for the answer of a search thread that is gone.
    searching_in: Option<PathBuf>,
    /// Whether the flow was drawn since the shell last called [`Page::background`], so the watch of the Downloads
    /// folder stops when the flow is left.
    drawn: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Sources,
    /// The sources read again when the page is shown again; the flow stays unless they changed.
    Refresh,
    Check,
    Install,
    /// `raul config set ttw.package`, as Settings saves it.
    Save,
    /// `raul detect`: the Fallout 3 folder on this machine.
    Detect,
    /// `raul config set game.fallout3`.
    SaveFallout3,
    /// `raul space`: the free space where the Instance is.
    Space,
    /// `raul mods list`: whether the Mod a finished install shows is still in the Instance.
    Mods,
}

impl Ttw {
    /// The flow in `state`, as a fixture shows it; it reads nothing by itself until its Instance changes.
    pub fn with(state: State) -> Ttw {
        let mut page = Ttw {
            state,
            ..Ttw::default()
        };
        page.visits.loaded = true;
        page
    }

    /// Looks for the package in `folder` rather than in the Downloads folder of the home folder.
    #[must_use]
    pub fn looking_in(mut self, folder: impl Into<PathBuf>) -> Ttw {
        self.downloads = Some(folder.into());
        self
    }

    /// The folder the search looks in.
    fn downloads(&self, home: Option<&Path>) -> PathBuf {
        self.downloads
            .clone()
            .unwrap_or_else(|| default_downloads(home))
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref()?;
        Some(match job {
            Job::Sources | Job::Refresh => Command::config_list(),
            Job::Detect => detect_command(),
            Job::SaveFallout3 => {
                Command::config_save(Key::Fallout3, self.saving_fallout3.as_deref()?)
            }
            Job::Check => check_command(i),
            Job::Space => space_command(i),
            Job::Mods => list_command(i),
            Job::Install => install_command(i, self.state.resuming),
            Job::Save => {
                let file = self.state.wizard.package()?;
                Command::config_save(Key::TtwPackage, file)
            }
        })
    }

    /// Starts the command of `job`, after the state moved to the step it runs.
    fn run(&mut self, cx: &mut PageCx<'_>, job: Job) {
        let Some(command) = self.command(job) else {
            return;
        };
        let moved = match job {
            Job::Sources => {
                self.state.loading();
                Ok(())
            }
            Job::Refresh => {
                self.refresh_failed = None;
                Ok(())
            }
            Job::Mods => Ok(()),
            Job::Detect => {
                self.looking_fallout3 = true;
                self.fallout3_missing = false;
                self.fallout3_failed = None;
                Ok(())
            }
            Job::SaveFallout3 => {
                self.fallout3_failed = None;
                Ok(())
            }
            Job::Space => {
                self.state.space_loading();
                Ok(())
            }
            Job::Check => self.state.checking(),
            Job::Install => self.state.installing(),
            Job::Save => {
                self.save_failed = None;
                Ok(())
            }
        };
        if moved.is_err() {
            return;
        }
        let problem = |e: ErrorText| Problem {
            id: e.id,
            cause: e.what.to_owned(),
            command: Some(command.shown()),
        };
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(job, id);
                if job == Job::Install {
                    self.install = Some(id);
                    self.started = Some(std::time::Instant::now());
                }
            }
            Err(e) => {
                let _ = match job {
                    Job::Sources => {
                        self.state.sources_failed(e.what.to_owned());
                        Ok(())
                    }
                    // A refresh that cannot start says so too; the flow keeps the sources it has. The mod list
                    // read is a background check and stays silent.
                    Job::Refresh => {
                        self.refresh_failed = Some(e.what.to_owned());
                        Ok(())
                    }
                    Job::Mods => Ok(()),
                    Job::Detect | Job::SaveFallout3 => {
                        self.looking_fallout3 = false;
                        self.fallout3_failed = Some(e.what.to_owned());
                        Ok(())
                    }
                    Job::Space => {
                        self.state.space_failed(e.what.to_owned());
                        Ok(())
                    }
                    Job::Check => self.state.check_failed(problem(e)),
                    Job::Install => self.state.install_failed(problem(e)),
                    Job::Save => {
                        self.save_failed = Some(e.what.to_owned());
                        Ok(())
                    }
                };
            }
        }
    }

    /// Saves `folder` as the Fallout 3 folder and uses it once it is saved.
    fn save_fallout3(&mut self, cx: &mut PageCx<'_>, folder: &str) {
        self.saving_fallout3 = Some(folder.to_owned());
        self.run(cx, Job::SaveFallout3);
    }

    /// Looks for the package in the Downloads folder, off the UI thread: a listing of two levels is quick, but a
    /// network share is not.
    fn find(&mut self, cx: &mut PageCx<'_>) {
        if self.state.found == Found::Searching {
            return;
        }
        self.state.searching();
        let home = cx.shell.home.as_deref();
        let folder = self.downloads(home);
        // Downloads first (the one the page was given), then the Desktop of the home folder.
        let folders = self.search_folders(folder.clone(), home);
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = cx.repaint.clone();
        self.searching_in = Some(folder.clone());
        std::thread::spawn(move || {
            let found = download::find(&folders);
            let _ = tx.send((folder, found));
            if let Some(repaint) = repaint {
                repaint.request_repaint();
            }
        });
        self.search = Some(rx);
    }

    /// The folders a search looks in: `downloads`, the Desktop of the home folder, then the folders
    /// Settings points at, without duplicates.
    fn search_folders(&self, downloads: PathBuf, home: Option<&Path>) -> Vec<PathBuf> {
        let mut folders = vec![downloads];
        if let Some(home) = home {
            folders.push(home.join("Desktop"));
        }
        if let Some(sources) = self.state.sources.ready() {
            for folder in sources.search_folders() {
                if !folders.contains(&folder) {
                    folders.push(folder);
                }
            }
        }
        folders
    }

    /// Starts watching the folders the search looks in. Nothing starts until the user asked for it.
    fn start_watch(&mut self, cx: &PageCx<'_>) {
        let home = cx.shell.home.as_deref();
        let folders = self.search_folders(self.downloads(home), home);
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let (flag, repaint) = (stop.clone(), cx.repaint.clone());
        // The files the person ignored stay ignored when the watch starts again.
        let mut refused = self.declined.clone();
        std::thread::spawn(move || {
            let mut settling: Option<Settling> = None;
            while !flag.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(WATCH_EVERY);
                // The newest file that is the package, or an archive that holds it (the same rule `raul ttw`
                // uses); a file that is growing is settled first.
                let Some(info) = download::newest_accepted(&folders, &mut refused) else {
                    settling = None;
                    continue;
                };
                let watched = settling.get_or_insert_with(|| Settling::new(info.path.clone()));
                if watched.path() != info.path {
                    *watched = Settling::new(info.path.clone());
                }
                if !watched.poll(WATCH_EVERY, Some(info.size)) {
                    continue;
                }
                let _ = tx.send(info);
                if let Some(repaint) = repaint {
                    repaint.request_repaint();
                }
                return;
            }
        });
        self.watch = Some(Watch { stop, found: rx });
    }

    /// Takes in a package the watch found and offers it: it is saved only once the person presses Use (B36). A watch
    /// thread that is gone (it died) is not waited for either (B38's rule).
    fn take_watch(&mut self, _cx: &mut PageCx<'_>) {
        let Some(watch) = &self.watch else {
            return;
        };
        match watch.found.try_recv() {
            Ok(answer) => {
                self.watch = None;
                self.offered = Some(answer);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.watch = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    /// The ask after the watch found a package (B36): Use saves it as the TTW package, Ignore leaves it where it is
    /// and keeps watching the folders, without offering the same file again.
    fn watch_offer(&mut self, ui: &mut egui::Ui, t: &Tokens, cx: &mut PageCx<'_>) {
        let Some(info) = self.offered.clone() else {
            return;
        };
        let name = info.path.file_name().map_or_else(
            || info.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        let (mut use_it, mut ignore) = (false, false);
        crate::blocks::notice_card(
            ui,
            t,
            Mark::Ok,
            &WATCH_ASK.replace("{file}", &name),
            "",
            |ui| {
                use_it = widgets::small_button(ui, ButtonKind::Primary, USE).clicked();
                ignore = widgets::small_button(ui, ButtonKind::Quiet, IGNORE).clicked();
            },
        );
        if use_it {
            self.offered = None;
            let folder = info.path.parent().unwrap_or(Path::new("")).to_path_buf();
            self.state.searched_package(&folder, Some(&info));
            self.use_found(cx);
        } else if ignore {
            self.offered = None;
            self.declined.insert(info.path, info.size);
            self.start_watch(cx);
        }
    }

    /// Takes in the answer of the search, once it is there. A search thread that ended without an answer (it died)
    /// counts as nothing found, so the row does not stay "Looking…" for the rest of the session.
    fn take_search(&mut self) {
        let Some(rx) = &self.search else {
            return;
        };
        match rx.try_recv() {
            Ok((folder, found)) => {
                self.state.searched_package(&folder, found.as_ref());
                self.search = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                let folder = self.searching_in.take().unwrap_or_default();
                self.state.searched_package(&folder, None);
                self.search = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    /// Saves the package found as the TTW package, with the same `raul config set` Settings runs for that key. The
    /// flow uses the file only once it is saved; when it is not, the state says why and the file stays as it was.
    fn use_found(&mut self, cx: &mut PageCx<'_>) {
        let Found::Found { file, .. } = &self.state.found else {
            return;
        };
        let file = file.clone();
        self.save_package(cx, &file);
    }

    /// Saves `file` as the TTW package and uses it once it is saved.
    fn save_package(&mut self, cx: &mut PageCx<'_>, file: &str) {
        self.save_failed = None;
        let command = Command::config_save(Key::TtwPackage, file);
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(Job::Save, id);
                self.unsaved_from = Some((
                    self.state.wizard.package().map(str::to_owned),
                    self.state.sources.ready().and_then(|s| s.package.clone()),
                ));
                self.state.use_package(file);
            }
            Err(e) => self.save_failed = Some(e.what.to_owned()),
        }
    }

    /// Puts back the package the flow had before the one found was chosen, when its save did not go through.
    fn restore_unsaved(&mut self) {
        if let Some((wizard, sources)) = self.unsaved_from.take() {
            self.state.restore_package(wizard, sources);
        }
    }

    /// Follows the Instance the shell knows: a new one starts the flow over. A command that runs for the old one
    /// ends first.
    fn follow_instance(&mut self, cx: &mut PageCx<'_>) {
        if cx.shell.instance == self.state.instance || self.state.busy() {
            return;
        }
        self.start_over(cx.shell.instance.clone());
        if self.state.instance.is_some() {
            self.run(cx, Job::Sources);
        }
    }

    /// The flow from its first step, for `instance`; the sources are read again on the next frame.
    fn start_over(&mut self, instance: Option<String>) {
        self.watch = None;
        self.offered = None;
        self.declined.clear();
        self.state = State::new(instance);
        self.install = None;
        self.search = None;
        self.save_failed = None;
        self.unsaved_from = None;
        self.edit = None;
        self.saving_fallout3 = None;
        self.looking_fallout3 = false;
        self.fallout3_missing = false;
        self.fallout3_failed = None;
        self.refresh_failed = None;
        self.searching_in = None;
        self.visits.loaded = false;
    }

    /// What the mod list says about the Mod a finished install shows: when it is gone (removed on the Mods page), the
    /// page follows the Instance and starts again at Sources, so a new install can be run.
    fn read_mods(&mut self, result: &Result<Output, String>) {
        if let Ok(out) = result
            && let Ok((_, mods)) = parse_list(&out.stdout)
            && self.state.finished_install()
            && !mods.iter().any(|m| m.name == TTW_MOD)
        {
            self.start_over(self.state.instance.clone());
        }
    }

    #[allow(clippy::too_many_lines)]
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            let command = self.command(job).map(|c| c.shown());
            let problem = |e: &ErrorText, cause: String| Problem {
                id: e.id,
                cause,
                command: command.clone(),
            };
            let _ = match job {
                Job::Sources => {
                    match read_config(&result) {
                        Ok(c) => {
                            self.refresh_failed = None;
                            self.state.sources_read(Sources::of(&c));
                        }
                        Err(why) => self.state.sources_failed(why),
                    }
                    Ok(())
                }
                Job::Refresh => {
                    match read_config(&result) {
                        Ok(c) => self.state.refreshed(Sources::of(&c)),
                        Err(why) => self.refresh_failed = Some(why),
                    }
                    Ok(())
                }
                Job::Mods => {
                    self.read_mods(&result);
                    Ok(())
                }
                Job::Detect => {
                    self.looking_fallout3 = false;
                    match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|o| parse_detect(&o.stdout, "fallout3"))
                    {
                        Ok(Some(folder)) => self.save_fallout3(cx, &folder),
                        Ok(None) => self.fallout3_missing = true,
                        Err(why) => self.fallout3_failed = Some(why),
                    }
                    Ok(())
                }
                Job::SaveFallout3 => {
                    let folder = self.saving_fallout3.take();
                    match super::settings::config_answer(&result) {
                        Ok(Answer::Entries(_)) => {
                            if let Some(folder) = folder {
                                self.state.use_fallout3(&folder);
                            }
                            self.edit = None;
                            cx.shell.status = Some(FALLOUT3_SAVED.to_owned());
                        }
                        Ok(Answer::Refused(r)) => self.fallout3_failed = Some(r.message.clone()),
                        Err(why) => self.fallout3_failed = Some(why),
                    }
                    Ok(())
                }
                Job::Space => {
                    match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|o| free_bytes_of(&o.stdout))
                    {
                        Ok(free) => self.state.space_read(free),
                        Err(why) => self.state.space_failed(why),
                    }
                    Ok(())
                }
                Job::Check => match report_of(&result) {
                    Ok(r) => {
                        let cause = r.message.clone().unwrap_or_default();
                        let e = failure_of(r.status, &CHECK_FAILED);
                        self.state.checked(r, problem(e, cause))
                    }
                    Err(why) => self.state.check_failed(problem(&CHECK_FAILED, why)),
                },
                Job::Install => {
                    self.install = None;
                    self.started = None;
                    match report_of(&result) {
                        Ok(r) => {
                            let e = match r.status {
                                Status::Cancelled => &INSTALL_CANCELLED,
                                status => failure_of(status, &INSTALL_FAILED),
                            };
                            let cause = r.message.clone().unwrap_or_default();
                            if r.status == Status::Success {
                                cx.shell.status = Some(INSTALLED_STATUS.to_owned());
                            }
                            self.state.installed(r, problem(e, cause))
                        }
                        Err(why) => self.state.install_failed(problem(&INSTALL_UNKNOWN, why)),
                    }
                }
                Job::Save => match super::settings::config_answer(&result) {
                    Ok(Answer::Refused(r)) => {
                        self.save_failed = Some(r.message.clone());
                        self.restore_unsaved();
                        Ok(())
                    }
                    Ok(Answer::Entries(_)) => {
                        self.unsaved_from = None;
                        self.edit = None;
                        cx.shell.status = Some(PACKAGE_SAVED.to_owned());
                        Ok(())
                    }
                    Err(why) => {
                        self.save_failed = Some(why);
                        self.restore_unsaved();
                        Ok(())
                    }
                },
            };
        }
        self.state.settle();
    }

    /// Takes the install job's progress from the job table.
    fn follow_install(&mut self, cx: &PageCx<'_>) {
        let Some(view) = self.install.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if matches!(view.state, JobState::Running | JobState::Cancelling) {
            self.state.progressed(Progress {
                phase: view.phase.clone(),
                done: view.done,
                total: view.total,
            });
        }
    }

    fn cancel(&mut self, cx: &mut PageCx<'_>) {
        let Some(id) = self.install else {
            return;
        };
        if cx.jobs.cancel(id).is_ok() {
            let _ = self.state.cancelling();
        } else {
            self.state.problem = Some(Problem {
                id: CANCEL_REFUSED.id,
                cause: String::new(),
                command: None,
            });
        }
    }

    fn problem_block(&self, ui: &mut egui::Ui, t: &Tokens) {
        let Some(p) = &self.state.problem else {
            return;
        };
        let e = ERRORS
            .iter()
            .chain(msg::SHELL_ERRORS)
            .chain(super::settings::ERRORS)
            .find(|e| e.id == p.id)
            .copied()
            .unwrap_or(INSTALL_FAILED);
        let said = (!p.cause.is_empty()).then_some(p.cause.as_str());
        if e.id == UNSUPPORTED_PACKAGE.id {
            // The raw line is for "Copy details" only: nothing in it is for the player to act on.
            shell::error_widget_copying(ui, t, e.detail, e.what, "", said.unwrap_or_default());
        } else {
            error_block(ui, t, &e, said);
        }
        ui.add_space(12.0);
    }

    /// Step 1: the Fallout 3 folder, as one row with its status and Browse and Find.
    fn fallout3_step(&mut self, ui: &mut egui::Ui, t: &Tokens, cx: &mut PageCx<'_>, s: &Sources) {
        let found = s.fallout3.is_some();
        let (tone, status) = if self.looking_fallout3 {
            (Tone::Neutral, STATUS_LOOKING)
        } else if found {
            (Tone::Ok, STATUS_FOUND)
        } else {
            (Tone::Warn, STATUS_NOT_FOUND)
        };
        let (browse, find, _) = picker_row(
            ui,
            t,
            ROW_FALLOUT3,
            s.fallout3.as_deref().unwrap_or(NO_FALLOUT3),
            found,
            (tone, status),
            Some((FIND, !self.looking_fallout3)),
            None,
        );
        if browse {
            self.browse(cx, Key::Fallout3, s.fallout3.as_deref());
        }
        if find {
            self.edit = None;
            self.run(cx, Job::Detect);
        }
        self.path_editor(ui, cx, Key::Fallout3);
        if !found && !self.looking_fallout3 {
            ui.add(egui::Label::new(RichText::new(FALLOUT3_HELP).color(t.muted.color())).wrap());
        }
        if self.fallout3_missing {
            ui.add_space(8.0);
            error_block(ui, t, &FALLOUT3_NOT_FOUND, None);
        }
        if let Some(why) = &self.fallout3_failed {
            ui.add_space(8.0);
            error_block(ui, t, &FALLOUT3_NOT_SAVED, Some(why));
        }
    }

    /// Step 2: the TTW installer file as one row, and where to get it.
    fn ttw_file_step(&mut self, ui: &mut egui::Ui, t: &Tokens, cx: &mut PageCx<'_>, s: &Sources) {
        let found = s.package.is_some();
        let searching = self.state.found == Found::Searching;
        let watching = self.watch.is_some() || self.offered.is_some();
        let (tone, status) = if found {
            (Tone::Ok, STATUS_FOUND)
        } else if searching {
            (Tone::Neutral, STATUS_LOOKING)
        } else if watching {
            (Tone::Neutral, STATUS_WAITING)
        } else {
            (Tone::Err, STATUS_NOT_FOUND)
        };
        let (browse, find, watch) = picker_row(
            ui,
            t,
            ROW_PACKAGE,
            s.package.as_deref().unwrap_or(NO_PACKAGE),
            found,
            (tone, status),
            (!found).then_some((FIND_IT, !searching)),
            (!found).then_some(if watching { STOP_WATCH } else { WATCH }),
        );
        if browse {
            self.browse(cx, Key::TtwPackage, s.package.as_deref());
        }
        if find {
            self.find(cx);
        }
        if watch {
            if watching {
                self.watch = None;
                self.offered = None;
            } else {
                self.start_watch(cx);
            }
        }
        self.path_editor(ui, cx, Key::TtwPackage);
        if !found {
            ui.add(egui::Label::new(RichText::new(GET_NOTE).color(t.muted.color())).wrap());
        }
        if widgets::small_button_icon(ui, ButtonKind::Quiet, Some(Icon::Link), GET_FILE).clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(DOWNLOAD_URL));
        }
        self.search_result(ui, t, cx);
        self.watch_offer(ui, t, cx);
    }

    /// Browse: the system dialog when one can open, else the field that takes the typed path.
    fn browse(&mut self, cx: &mut PageCx<'_>, key: Key, current: Option<&str>) {
        if !cx.shell.picker.available() {
            self.toggle_edit(key, current);
            return;
        }
        let start = current
            .map(PathBuf::from)
            .and_then(|p| {
                if p.is_dir() {
                    Some(p)
                } else {
                    p.parent().map(Path::to_path_buf)
                }
            })
            .or_else(|| (key == Key::TtwPackage).then(|| self.downloads(cx.shell.home.as_deref())));
        let ask = if key == Key::Fallout3 {
            Ask::folder(ROW_FALLOUT3, start)
        } else {
            Ask::file(ROW_PACKAGE, &["7z", "zip", "rar", "mpi", "ttw"], start)
        };
        cx.shell
            .picker
            .ask(&format!("ttw.{}", key.name()), ask, cx.repaint.clone());
    }

    /// Saves the path a dialog gave; Cancel changes nothing; a dialog that cannot open shows the typed path.
    fn take_picked(&mut self, cx: &mut PageCx<'_>) {
        for (tag, key) in [
            ("ttw.game.fallout3", Key::Fallout3),
            ("ttw.ttw.package", Key::TtwPackage),
        ] {
            match cx.shell.picker.take(tag) {
                Some(Reply::Chosen(path)) => {
                    self.edit = None;
                    let path = path.to_string_lossy();
                    if key == Key::Fallout3 {
                        self.save_fallout3(cx, &path);
                    } else {
                        self.save_package(cx, &path);
                    }
                }
                Some(Reply::Unavailable) => {
                    let current = self.state.sources.ready().and_then(|s| {
                        if key == Key::Fallout3 {
                            s.fallout3.clone()
                        } else {
                            s.package.clone()
                        }
                    });
                    self.edit = Some((key, current.unwrap_or_default()));
                }
                Some(Reply::Cancelled) | None => {}
            }
        }
    }

    /// Opens or closes the field that takes a typed path for `key`; it starts with the path the setting has.
    fn toggle_edit(&mut self, key: Key, current: Option<&str>) {
        self.edit = match self.edit {
            Some((open, _)) if open == key => None,
            _ => Some((key, current.unwrap_or_default().to_owned())),
        };
    }

    /// The field under a row that Browse opened: a path to type or paste, and the button that saves it.
    fn path_editor(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, key: Key) {
        let Some((open, draft)) = &mut self.edit else {
            return;
        };
        if *open != key {
            return;
        }
        let mut save = false;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                let button = if key == Key::Fallout3 {
                    USE_FOLDER
                } else {
                    USE_THIS
                };
                let width = (ui.available_width() - 160.0).max(120.0);
                let edit = crate::widgets::TextField::new(draft, PATH_HINT)
                    .path()
                    .width(width)
                    .show(ui);
                let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let can = !draft.trim().is_empty();
                let pressed = ui
                    .add_enabled_ui(can, |ui| {
                        widgets::small_button(ui, ButtonKind::Primary, button)
                    })
                    .inner
                    .clicked();
                save = can && (pressed || entered);
            });
        });
        if save {
            let path = draft.trim().to_owned();
            if key == Key::Fallout3 {
                self.save_fallout3(cx, &path);
            } else {
                self.save_package(cx, &path);
            }
        }
    }

    /// What the search for the package found: the file with "Use this file", or where it looked.
    fn search_result(&mut self, ui: &mut egui::Ui, t: &Tokens, cx: &mut PageCx<'_>) {
        match self.state.found.clone() {
            Found::Idle => {}
            Found::Searching => {
                crate::blocks::notice_card(ui, t, Mark::Working, FINDING, "", |_| ());
            }
            Found::Found { file, size, .. } => {
                let detail = if size > 0 {
                    format!("{file} ({})", size_text(size))
                } else {
                    file
                };
                let mut used = false;
                crate::blocks::notice_card(ui, t, Mark::Ok, FOUND, &detail, |ui| {
                    used = widgets::small_button(ui, ButtonKind::Primary, USE_THIS).clicked();
                });
                if used {
                    self.use_found(cx);
                }
            }
            Found::NotFound { folder } => {
                crate::blocks::notice_card(
                    ui,
                    t,
                    Mark::Info,
                    NOT_FOUND,
                    &format!("{LOOKED_IN} {folder}"),
                    |_| (),
                );
            }
        }
        if let Some(why) = &self.save_failed {
            error_block(ui, t, &PACKAGE_NOT_SAVED, Some(why));
        }
    }

    /// The line of the Space row: what is free and what the install needs.
    fn space_line(&self) -> String {
        let need = gb(self.state.needed_bytes());
        match &self.state.space {
            Fetch::Idle | Fetch::Loading => SPACE_READING.to_owned(),
            Fetch::Failed(_) => SPACE_UNKNOWN.replace("{need}", &need),
            Fetch::Ready(free) => {
                let line = if self.state.space_missing().is_some() {
                    SPACE_SHORT
                } else {
                    SPACE_ENOUGH
                };
                line.replace("{free}", &gb(*free)).replace("{need}", &need)
            }
        }
    }

    /// Step 3: three rows before the install (space, time, where it lands), the progress while it runs.
    fn install_step(&mut self, ui: &mut egui::Ui, t: &Tokens, instance: &str, cx: &mut PageCx<'_>) {
        if matches!(
            self.state.wizard.flow.step(),
            FlowStep::Applying | FlowStep::Cancelling
        ) {
            self.progress_body(ui, t);
            return;
        }
        if self.state.done() {
            return;
        }
        if self.state.wizard.flow.step() == FlowStep::Planning {
            crate::blocks::notice_card(ui, t, Mark::Working, CHECKING, "", |_| ());
            return;
        }
        ui.spacing_mut().item_spacing.y = crate::layout::ROWS_GAP;
        let space = self.space_line();
        let short = self.state.space_missing().is_some();
        widgets::Row {
            title: FACT_SPACE,
            sub: None,
            selected: false,
        }
        .show(ui, |ui| {
            let tone = if short { Tone::Err } else { Tone::Ok };
            widgets::status_text(ui, tone, &space);
        });
        for (label, value) in [(FACT_TIME, TIME), (FACT_AS, ADDED_AS)] {
            widgets::Row {
                title: label,
                sub: None,
                selected: false,
            }
            .show(ui, |ui| {
                crate::widgets::copyable(ui, RichText::new(value).color(t.text.color()));
            });
        }
        if short {
            space_notice(ui, t, instance, cx);
        }
    }

    /// Step 4: the Mod that was added.
    fn done_step(&self, ui: &mut egui::Ui, t: &Tokens, _instance: &str) {
        if self.state.outcome() == Some(Outcome::Completed) {
            crate::blocks::notice_card(ui, t, Mark::Ok, DONE_TITLE, DONE_BODY, |_| ());
            if let Some(r) = &self.state.result
                && let Some((line, list)) = redirected_note(r)
            {
                crate::blocks::notice_card(ui, t, Mark::Warning, &line, "", |ui| {
                    if widgets::small_button(ui, ButtonKind::Ghost, msg::COPY_DETAILS).clicked() {
                        ui.ctx()
                            .copy_text(shell::copy_text(REDIRECTED_DOING, &line, &list));
                    }
                });
            }
        }
    }

    /// The install on its way: the turning mark, the phase, the share done and the minutes left, and the bar.
    fn progress_body(&self, ui: &mut egui::Ui, t: &Tokens) {
        let p = self.state.progress.clone().unwrap_or_default();
        let mut line = String::new();
        if let Some(f) = p.fraction() {
            line = format!("{} %", percent(f));
            if let Some(m) = self.minutes_left(f) {
                line.push_str(" · ");
                line.push_str(&MINUTES_LEFT.replace("{m}", &m.to_string()));
            }
        }
        let what = if line.is_empty() {
            phase_words(&p.phase).to_owned()
        } else {
            format!("{} {line}", phase_words(&p.phase))
        };
        // A phase without a total has no share to show: the bar slides.
        crate::blocks::working_card(ui, t, &what, Some(p.fraction()));
    }

    /// Whole minutes the install still needs, from the time it took so far; none before it has run a while.
    fn minutes_left(&self, fraction: f32) -> Option<u64> {
        minutes_left(fraction, self.started?.elapsed().as_secs_f32())
    }

    /// The buttons of the flow, for the floating action bar: the step's one primary button, Back and Close, drawn
    /// right to left, so the primary button comes first (UI-RULES A1, G3).
    fn buttons(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if self.state.instance.is_none() || self.state.sources.ready().is_none() {
            // The flow shows before its sources are read, and when they cannot be read: Close is there from the
            // start, so the flow is never without a way out.
            if widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::X), CLOSE).clicked() {
                cx.shell.go_to = Some(View::Page(PageId::Mods));
            }
            return;
        }
        let flow = self.state.wizard.flow.step();
        let step = self.state.step;
        if matches!(flow, FlowStep::Applying | FlowStep::Cancelling) {
            let cancelling = flow == FlowStep::Cancelling;
            if widgets::bar_button(ui, !cancelling, ButtonKind::Ghost, None, CANCEL).clicked() {
                self.cancel(cx);
            }
            return;
        }
        match step {
            Step::Done => {
                if ui.add(shell::primary_button(&t, DONE)).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Home));
                }
            }
            Step::Install if self.state.done() => {
                if self.state.resumable() {
                    if ui.add(shell::primary_button(&t, RESUME)).clicked() {
                        self.state.again(true);
                    }
                } else if ui.add(shell::primary_button(&t, TRY_AGAIN)).clicked() {
                    self.state.again(false);
                }
            }
            step => {
                let label = match step {
                    Step::Fallout3 => NEXT_TTW_FILE,
                    Step::TtwFile => NEXT_INSTALL,
                    _ if self.state.resuming => RESUME,
                    _ => INSTALL,
                };
                let next = widgets::bar_button(
                    ui,
                    self.state.can_next(),
                    ButtonKind::Primary,
                    (step == Step::Install || label == INSTALL).then_some(Icon::Dl),
                    label,
                );
                if next.clicked() {
                    if step == Step::Install {
                        self.run(cx, Job::Install);
                    } else {
                        self.state.next();
                    }
                }
                if step == Step::Install
                    && self.state.problem.is_some()
                    && widgets::bar_button(
                        ui,
                        true,
                        ButtonKind::Ghost,
                        Some(Icon::Refresh),
                        CHECK_AGAIN,
                    )
                    .clicked()
                {
                    self.run(cx, Job::Check);
                }
                if step != Step::Fallout3
                    && widgets::bar_button(ui, !self.state.busy(), ButtonKind::Ghost, None, BACK)
                        .clicked()
                {
                    self.state.back();
                }
            }
        }
        if widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::X), CLOSE).clicked() {
            cx.shell.go_to = Some(View::Page(PageId::Mods));
        }
    }
}

impl Page for Ttw {
    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.install
            .map(|id| super::RunningJob {
                id,
                label: INSTALL_JOB,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: JobId, cx: &mut PageCx<'_>) {
        if self.install == Some(id) {
            self.cancel(cx);
        }
    }

    fn view(&self) -> View {
        View::Flow(Flow::Ttw)
    }

    fn title(&self) -> &'static str {
        TITLE
    }

    fn state_line(&self) -> String {
        let s = &self.state;
        if s.instance.is_none() {
            return STATE_NO_INSTANCE.to_owned();
        }
        if s.sources.is_pending() {
            return STATE_READING.to_owned();
        }
        STATE_STEP.replace("{n}", &s.step.number().to_string())
    }

    fn pinned(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The step bar stays under the page header when the content scrolls.
        if self.state.instance.is_some() && self.state.sources.ready().is_some() {
            let names = Step::ALL.map(step_name);
            let state_notes = self.state.notes();
            let failed: Vec<usize> = state_notes
                .iter()
                .enumerate()
                .filter(|(_, n)| matches!(n, StepNote::NotFound | StepNote::Failed))
                .map(|(i, _)| i)
                .collect();
            let notes = state_notes.map(note_words);
            let notes: Vec<&str> = notes.iter().map(String::as_str).collect();
            stepper::stepper_failed(
                ui,
                cx.tokens,
                &names,
                &notes,
                &failed,
                self.state.step.number() - 1,
                false,
            );
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.buttons(ui, cx);
    }

    fn background(&mut self, _cx: &mut PageCx<'_>) {
        // The watch of the Downloads folder only runs while the flow is on the screen: another page stops it, and
        // coming back offers the watch again. The shell calls this before it draws the open page, so a flow that
        // was not drawn since the last call has been left.
        if !std::mem::take(&mut self.drawn) {
            self.watch = None;
            // What the watch found goes with it: coming back shows no question of a watch that is no longer on.
            self.offered = None;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.drawn = true;
        let back = self.visits.returned(ui.ctx());
        self.take_search();
        self.take_watch(cx);
        self.follow_instance(cx);
        if !self.visits.loaded {
            self.visits.loaded = true;
            if self.state.sources == Fetch::Idle {
                self.run(cx, Job::Sources);
            }
        } else if back && self.state.sources.ready().is_some() && !self.state.busy() {
            // Shown again: the sources may have changed in Settings; the flow starts over only if they did.
            self.run(cx, Job::Refresh);
        }
        if back && self.state.finished_install() {
            // Shown again after an install: the Mod may have been removed since.
            self.run(cx, Job::Mods);
        }
        self.take_answers(cx);
        self.take_picked(cx);
        self.follow_install(cx);
        if self.state.needs_check() {
            self.run(cx, Job::Check);
        }
        if self.state.step == Step::Install
            && self.state.space == Fetch::Idle
            && self.state.instance.is_some()
        {
            self.run(cx, Job::Space);
        }
        let Some(instance) = self.state.instance.clone() else {
            ui.label(NO_INSTANCE);
            ui.add_space(8.0);
            if crate::widgets::button(ui, crate::widgets::ButtonKind::Ghost, OPEN_SETTINGS)
                .clicked()
            {
                cx.shell.go_to = Some(View::Page(PageId::Settings));
            }
            return;
        };
        let sources = match &self.state.sources {
            Fetch::Idle | Fetch::Loading => {
                waiting(ui, &t, READING, &Command::config_list());
                return;
            }
            Fetch::Failed(why) => {
                error_block(ui, &t, &SOURCES_UNREADABLE, Some(why));
                ui.add_space(8.0);
                if widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), CHECK_AGAIN)
                    .clicked()
                {
                    self.run(cx, Job::Sources);
                }
                return;
            }
            Fetch::Ready(s) => s.clone(),
        };
        self.problem_block(ui, &t);
        match self.state.step {
            Step::Fallout3 => self.fallout3_step(ui, &t, cx, &sources),
            Step::TtwFile => self.ttw_file_step(ui, &t, cx, &sources),
            Step::Install => self.install_step(ui, &t, &instance, cx),
            Step::Done => self.done_step(ui, &t, &instance),
        }
        // A re-read of the sources that failed left the ones shown in place; say so, or the old values look fresh.
        if let Some(why) = &self.refresh_failed {
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(RichText::new(REFRESH_FAILED).color(t.warn.color()))
                    .wrap()
                    .selectable(true),
            )
            .on_hover_text(why.clone());
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// The least width at which the low-space notice has its buttons beside its words; below it they go under them.
const NOTICE_SIDE_BY_SIDE: f32 = 560.0;

/// The notice that there is not enough space, with the demo's two ways out. No `raul` command cleans the download
/// cache (ADR-0003), so "Free up space…" opens the folder that keeps the downloaded archives.
fn space_notice(ui: &mut egui::Ui, t: &Tokens, instance: &str, cx: &mut PageCx<'_>) {
    let button = |ui: &mut egui::Ui, label: &str| {
        widgets::small_button(ui, ButtonKind::Secondary, label).clicked()
    };
    let (mut free, mut storage) = (false, false);
    if ui.available_width() >= NOTICE_SIDE_BY_SIDE {
        crate::blocks::notice_card(ui, t, Mark::Problem, SPACE_TITLE, SPACE_BODY, |ui| {
            // Laid out right to left.
            storage = button(ui, CHANGE_STORAGE);
            free = button(ui, FREE_SPACE);
        });
    } else {
        crate::blocks::notice_card(ui, t, Mark::Problem, SPACE_TITLE, SPACE_BODY, |_| ());
        ui.horizontal_wrapped(|ui| {
            free = button(ui, FREE_SPACE);
            storage = button(ui, CHANGE_STORAGE);
        });
    }
    if free {
        super::bug_report::open_folder(ui.ctx(), &super::settings::download_cache(instance));
    }
    if storage {
        cx.shell.go_to = Some(View::Page(PageId::Settings));
    }
}

/// Whole minutes left when `fraction` is done after `secs` seconds; none while there is too little to go on.
fn minutes_left(fraction: f32, secs: f32) -> Option<u64> {
    if fraction < 0.02 || secs < 5.0 {
        return None;
    }
    let left = secs * (1.0 - fraction) / fraction;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let minutes = (left / 60.0).ceil() as u64;
    Some(minutes.max(1))
}

/// The report a finished `raul ttw --json` printed, whatever its status, or why there is none.
pub(super) fn report_of(result: &Result<Output, String>) -> Result<Report, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    let r = TtwReport::from_output(out).map_err(|e| {
        let what = e.view_error().what;
        if what.is_empty() {
            UNREADABLE.to_owned()
        } else {
            what
        }
    })?;
    let (redirected_total, redirected) = redirected_of(r.ttwright.as_ref());
    Ok(Report {
        status: r.status,
        dry_run: r.dry_run,
        plugins: r.plugins_enabled,
        files: r.files,
        resumable: r.resumable,
        tool: r.tool.map(|t| t.name),
        code: r.error.as_ref().map(|e| e.code.clone()),
        message: r.error.map(|e| e.message),
        redirected_total,
        redirected,
    })
}

/// The files the installer redirected, from its own result document: how many in all and the ones it listed.
fn redirected_of(doc: Option<&serde_json::Value>) -> (u64, Vec<Redirected>) {
    let Some(doc) = doc else {
        return (0, Vec::new());
    };
    let text = |v: &serde_json::Value, key: &str| {
        v.get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let listed: Vec<Redirected> = doc
        .get("redirected")
        .and_then(serde_json::Value::as_array)
        .map_or_else(Vec::new, |files| {
            files
                .iter()
                .map(|f| Redirected {
                    location: text(f, "location"),
                    target: text(f, "target"),
                    written_to: text(f, "written_to"),
                })
                .collect()
        });
    let total = doc
        .get("redirected_total")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0)
        .max(listed.len() as u64);
    (total, listed)
}

/// The note under a finished install about redirected files, and the list for Copy details.
fn redirected_note(r: &Report) -> Option<(String, String)> {
    if r.redirected_total == 0 {
        return None;
    }
    let line = REDIRECTED
        .replace("{n}", &r.redirected_total.to_string())
        .replace("{folder}", REDIRECTED_FOLDER);
    let mut list = format!(
        "{} files redirected to {REDIRECTED_FOLDER}\n",
        r.redirected_total
    );
    for f in &r.redirected {
        let _ = writeln!(list, "{}: {} -> {}", f.location, f.target, f.written_to);
    }
    if r.redirected_total > r.redirected.len() as u64 {
        let _ = writeln!(
            list,
            "... and {} more not listed",
            r.redirected_total - r.redirected.len() as u64
        );
    }
    Some((line, list))
}

/// A share as a whole percentage, 0 to 100.
fn percent(fraction: f32) -> u8 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let p = (fraction.clamp(0.0, 1.0) * 100.0).round() as u8;
    p
}

fn step_name(step: Step) -> &'static str {
    match step {
        Step::Fallout3 => STEP_FALLOUT3,
        Step::TtwFile => STEP_TTW_FILE,
        Step::Install => STEP_INSTALL,
        Step::Done => STEP_DONE,
    }
}

/// The words of the status line under a step of the rail.
fn note_words(note: StepNote) -> String {
    match note {
        StepNote::Found => NOTE_FOUND.to_owned(),
        StepNote::NotFound => NOTE_NOT_FOUND.to_owned(),
        StepNote::Waiting => NOTE_WAITING.to_owned(),
        StepNote::Running => NOTE_RUNNING.to_owned(),
        StepNote::Percent(p) => NOTE_PERCENT.replace("{p}", &p.to_string()),
        StepNote::Done => DONE.to_owned(),
        StepNote::Failed => NOTE_FAILED.to_owned(),
        StepNote::UpToDate => NOTE_UP_TO_DATE.to_owned(),
    }
}

/// The words of a phase of the install's stream.
pub(super) fn phase_words(phase: &str) -> &'static str {
    match phase {
        "package" => PHASE_PACKAGE,
        "assets" => PHASE_ASSETS,
        "archives" => PHASE_ARCHIVES,
        "post_install" => PHASE_POST,
        "add_mod" => PHASE_ADD_MOD,
        "" => PHASE_STARTING,
        _ => PHASE_WORKING,
    }
}

/// A size in bytes as megabytes or gigabytes, for the package found.
fn size_text(bytes: u64) -> String {
    const MB: u64 = 1_000_000;
    if bytes >= 1_000 * MB {
        format!(
            "{}.{} GB",
            bytes / (1_000 * MB),
            bytes % (1_000 * MB) / (100 * MB)
        )
    } else {
        format!("{} MB", bytes / MB)
    }
}

/// The gap between a row's name and its path.
const PATH_GAP: f32 = 24.0;

/// The end of a path that fits in `width` points, in the monospace font: the start is cut with an ellipsis, so the
/// end of a long path stays visible.
fn path_tail(ui: &egui::Ui, text: &str, width: f32) -> String {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
    };
    if measure(text) <= width {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    (1..chars.len())
        .map(|cut| {
            std::iter::once('…')
                .chain(chars[cut..].iter().copied())
                .collect::<String>()
        })
        .find(|candidate| measure(candidate) <= width)
        .unwrap_or_else(|| "…".to_owned())
}

/// One input as a card row, like the demo's: its label and value (a path, shown from its end, with the whole in a
/// tooltip), then its status, Browse, and when given Find (with its label and whether it can be pressed) and a
/// watch button (its label). Returns whether Browse, Find and the watch button were pressed.
#[allow(clippy::too_many_arguments)]
fn picker_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    label: &str,
    value: &str,
    is_path: bool,
    status: (Tone, &str),
    find: Option<(&str, bool)>,
    watch: Option<&str>,
) -> (bool, bool, bool) {
    let (mut browse, mut found, mut watched) = (false, false, false);
    widgets::row_frame(ui, false, |ui| {
        let size = egui::vec2(ui.available_width(), 40.0);
        ui.allocate_ui_with_layout(
            size,
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                if let Some(name) = watch {
                    watched =
                        widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Eye), name)
                            .clicked();
                }
                if let Some((name, enabled)) = find {
                    found = ui
                        .add_enabled_ui(enabled, |ui| {
                            widgets::small_button_icon(
                                ui,
                                ButtonKind::Quiet,
                                Some(Icon::Search),
                                name,
                            )
                        })
                        .inner
                        .clicked();
                }
                browse =
                    widgets::small_button_icon(ui, ButtonKind::Quiet, Some(Icon::Folder), BROWSE)
                        .clicked();
                widgets::status_text(ui, status.0, status.1);
                if is_path {
                    // The demo's row: the name at the left, the mono path right-aligned before the status, so the
                    // end of a long path is what shows.
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.label(RichText::new(label).color(t.text.color()));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let shown = path_tail(ui, value, ui.available_width() - PATH_GAP);
                            crate::widgets::copyable(
                                ui,
                                RichText::new(shown).monospace().color(t.muted.color()),
                            )
                            .on_hover_text(value);
                        });
                    });
                } else {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(label).color(t.text.color()));
                            ui.add(
                                egui::Label::new(RichText::new(value).color(t.muted.color()))
                                    .truncate(),
                            )
                            .on_hover_text(value);
                        });
                    });
                }
            },
        );
    });
    (browse, found, watched)
}

/// Label and value rows; a path value is monospace and truncates with the whole in a tooltip.
/// Bytes as whole gigabytes, rounded up, so a shortage is never understated.
fn gb(bytes: u64) -> String {
    // Decimal gigabytes, as the demo and drive tools show them.
    const GB: u64 = 1000 * 1000 * 1000;
    bytes.div_ceil(GB).to_string()
}

const INSTANCE: &str = "/users/player/raul-storage/instance";
const FALLOUT3: &str = "/games/steamapps/common/Fallout 3 goty";
const PACKAGE: &str = "/users/player/Downloads/TTW_3.4.0.mpi";
const DOWNLOADS: &str = "/users/player/Downloads";

fn sources(fallout3: Option<&str>, package: Option<&str>) -> Sources {
    Sources {
        fallout3: fallout3.map(str::to_owned),
        newvegas: None,
        package: package.map(str::to_owned),
    }
}

fn at(step: Step, sources: Sources) -> State {
    let mut s = State::new(Some(INSTANCE.to_owned()));
    s.sources_read(sources);
    s.step = step;
    s
}

fn output_state() -> State {
    at(Step::Install, sources(Some(FALLOUT3), Some(PACKAGE)))
}

/// `state` with the free space read: `Some(gigabytes)`, or unreadable.
fn with_space(mut state: State, gigabytes: Option<u64>) -> State {
    match gigabytes {
        Some(g) => state.space_read(g * 1000 * 1000 * 1000),
        None => state.space_failed("the folder could not be read".to_owned()),
    }
    state
}

fn reviewed() -> State {
    let mut s = at(Step::Install, sources(Some(FALLOUT3), Some(PACKAGE)));
    let _ = s.checking();
    let _ = s.checked(
        Report {
            tool: Some("ttwright".to_owned()),
            ..Report::of(Status::Success, true)
        },
        problem(&CHECK_FAILED, ""),
    );
    s
}

fn installing(done: u64, total: Option<u64>) -> State {
    let mut s = reviewed();
    let _ = s.installing();
    s.progressed(Progress {
        phase: "assets".to_owned(),
        done,
        total,
    });
    s
}

/// The error a run that did not succeed shows: a package the Component refuses as unsupported has its own words,
/// every other status shows `other`.
fn failure_of(status: Status, other: &'static ErrorText) -> &'static ErrorText {
    if status == Status::Unsupported {
        &UNSUPPORTED_PACKAGE
    } else {
        other
    }
}

fn problem(e: &ErrorText, cause: &str) -> Problem {
    Problem {
        id: e.id,
        cause: cause.to_owned(),
        command: Some(check_command(INSTANCE).shown()),
    }
}

fn fixture(name: &'static str, state: State) -> Fixture {
    Fixture {
        name,
        page: Box::new(Ttw::with(state)),
        shell: ShellState {
            instance: Some(INSTANCE.to_owned()),
            new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
            ..ShellState::default()
        },
    }
}

/// A fixture of the flow in `state`, looking for the package in the Downloads folder of the example player.
fn looking(name: &'static str, state: State) -> Fixture {
    Fixture {
        page: Box::new(Ttw::with(state).looking_in(DOWNLOADS)),
        ..fixture(name, State::default())
    }
}

/// The states the tests run.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let mut loading = State::new(Some(INSTANCE.to_owned()));
    loading.loading();
    let mut unreadable = State::new(Some(INSTANCE.to_owned()));
    unreadable.sources_failed("the configuration file is not valid TOML".to_owned());
    let mut checking = at(Step::Install, sources(Some(FALLOUT3), Some(PACKAGE)));
    let _ = checking.checking();
    let mut check_failed = at(Step::Install, sources(Some(FALLOUT3), Some(PACKAGE)));
    let _ = check_failed.checking();
    let _ = check_failed.checked(
        Report {
            code: Some("unsupported".to_owned()),
            message: Some("the package version is not supported by this installer".to_owned()),
            ..Report::of(Status::Unsupported, true)
        },
        problem(
            failure_of(Status::Unsupported, &CHECK_FAILED),
            "ttwright does not support this TTW package; nothing was written (unsupported_feature): the manifest uses the audio parameter `audio_param:-c`",
        ),
    );
    let mut cancelling = installing(12, Some(48));
    let _ = cancelling.cancelling();
    let mut installed = installing(48, Some(48));
    let plugins: Vec<String> = (1..=40)
        .map(|i| format!("SampleWorldPart{i:02}.esm"))
        .collect();
    let _ = installed.installed(
        Report {
            plugins,
            files: Some(41_872),
            ..Report::of(Status::Success, false)
        },
        problem(&INSTALL_FAILED, ""),
    );
    let mut redirected = installing(48, Some(48));
    let _ = redirected.installed(
        Report {
            plugins: vec!["TaleOfTwoWastelands.esm".to_owned()],
            files: Some(41_872),
            redirected_total: 120,
            redirected: (1..=3)
                .map(|i| Redirected {
                    location: "FNV Root".to_owned(),
                    target: format!("/games/steamapps/common/Fallout New Vegas/Data/Sample{i}.bsa"),
                    written_to: format!("_ttwright_game_root/FNV Root/Data/Sample{i}.bsa"),
                })
                .collect(),
            ..Report::of(Status::Success, false)
        },
        problem(&INSTALL_FAILED, ""),
    );
    let mut cancelled = installing(30, Some(48));
    let _ = cancelled.cancelling();
    let _ = cancelled.installed(
        Report {
            resumable: true,
            ..Report::of(Status::Cancelled, false)
        },
        Problem {
            command: Some(install_command(INSTANCE, false).shown()),
            ..problem(&INSTALL_CANCELLED, "cancelled on request")
        },
    );
    let mut unknown = installing(30, Some(48));
    let _ = unknown.install_failed(Problem {
        command: Some(install_command(INSTANCE, false).shown()),
        ..problem(
            &INSTALL_UNKNOWN,
            "The run stopped before it said how it ended.",
        )
    });
    let long_path = "/users/player/a folder with a very long name that keeps going on and on/and another one/Fallout 3 goty";
    // The search runs: its answer is not in yet, so the page shows it looking.
    let mut searching = at(Step::TtwFile, sources(Some(FALLOUT3), None));
    searching.searching();
    let mut found = at(Step::TtwFile, sources(Some(FALLOUT3), None));
    found.searched(
        std::path::Path::new(DOWNLOADS),
        Some(std::path::Path::new(PACKAGE)),
    );
    let mut not_found = at(Step::TtwFile, sources(Some(FALLOUT3), None));
    not_found.searched(std::path::Path::new(DOWNLOADS), None);
    vec![
        Fixture {
            name: "no-instance",
            page: Box::new(Ttw::with(State::default())),
            shell: ShellState::default(),
        },
        fixture("loading", loading),
        fixture("unreadable", unreadable),
        fixture("fallout3-missing", at(Step::Fallout3, sources(None, None))),
        fixture(
            "fallout3-found",
            at(Step::Fallout3, sources(Some(FALLOUT3), Some(PACKAGE))),
        ),
        fixture(
            "fallout3-long-text",
            at(Step::Fallout3, sources(Some(long_path), Some(PACKAGE))),
        ),
        fixture(
            "file-ready",
            at(Step::TtwFile, sources(Some(FALLOUT3), Some(PACKAGE))),
        ),
        looking("file-search", searching),
        looking("file-found", found),
        looking("file-not-found", not_found),
        fixture("install-space", with_space(output_state(), Some(120))),
        fixture("install-space-short", with_space(output_state(), Some(12))),
        fixture("install-space-unknown", with_space(output_state(), None)),
        fixture("checking", checking),
        fixture("check-failed", check_failed),
        fixture("install-review", reviewed()),
        fixture("installing", installing(12, Some(48))),
        fixture("installing-no-estimate", installing(0, None)),
        fixture("cancelling", cancelling),
        fixture("installed", installed),
        fixture("installed-redirected", redirected),
        fixture("cancelled", cancelled),
        fixture("unknown", unknown),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(code: i64, stdout: &str) -> Output {
        Output {
            code: Some(code),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        }
    }

    // The result document of the command; its `profile` field is internal and never shown.
    const RESULT: &str = concat!(
        r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"cancelled","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":true,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":{"code":"cancelled","message":"stopped","ttwright_code":"cancelled"}}}"#,
        "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"cancelled\",\"exit_code\":4,\"code\":\"cancelled\",\"message\":\"stopped\",\"resumable\":true,\"changed\":false}"
    );

    #[test]
    fn a_mod_list_without_the_ttw_mod_sends_a_finished_install_back_to_sources() {
        let list = |mods: &[&str]| {
            let rows: Vec<String> = mods
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    format!(
                        r#"{{"position":{i},"name":"{name}","state":"enabled","kind":"mod","installed":true}}"#
                    )
                })
                .collect();
            Ok(output(
                0,
                &format!(r#"{{"profile":"Default","mods":[{}]}}"#, rows.join(",")),
            ))
        };
        let mut done = installing(1, Some(1));
        done.installed(
            Report::of(Status::Success, false),
            problem(&INSTALL_FAILED, ""),
        )
        .unwrap();
        assert!(done.finished_install());
        let mut page = Ttw::with(done);
        page.visits.loaded = true;
        page.read_mods(&list(&[TTW_MOD, "Other"]));
        assert!(
            page.state.finished_install(),
            "the Mod is there: the page keeps its result"
        );
        page.read_mods(&Err("no answer".to_owned()));
        assert!(
            page.state.finished_install(),
            "an unreadable answer changes nothing"
        );
        page.read_mods(&list(&["Other"]));
        assert!(!page.state.finished_install() && page.state.step == Step::Fallout3);
        assert!(
            !page.visits.loaded,
            "the sources are read again on the next frame"
        );
        assert!(page.state.instance.is_some(), "the Instance stays");
    }

    #[test]
    fn a_ttw_stream_becomes_the_report_the_page_shows() {
        let r = report_of(&Ok(output(4, RESULT))).unwrap();
        assert_eq!(r.status, Status::Cancelled);
        assert!(r.resumable);
        assert_eq!(r.tool.as_deref(), Some("ttwright"), "no Component version");
        assert_eq!(r.code.as_deref(), Some("cancelled"));
        assert_eq!(r.message.as_deref(), Some("stopped"));
        assert!(report_of(&Ok(output(0, "not a stream"))).is_err());
        assert_eq!(report_of(&Err("no raul".into())).unwrap_err(), "no raul");
    }

    #[test]
    fn an_unsupported_package_says_the_toolbox_cannot_install_it_yet() {
        use egui_kittest::kittest::Queryable;
        assert_eq!(
            failure_of(Status::Unsupported, &CHECK_FAILED).id,
            UNSUPPORTED_PACKAGE.id
        );
        assert_eq!(
            failure_of(Status::Failed, &INSTALL_FAILED).id,
            INSTALL_FAILED.id
        );
        let page = fixtures()
            .into_iter()
            .find(|f| f.name == "check-failed")
            .expect("the unsupported package fixture");
        let mut h = harness(page, std::sync::Arc::new(Recording::default()));
        h.run();
        h.get_by_label(UNSUPPORTED_PACKAGE.what);
        // The detail shows once, and the raw line stays off the screen.
        assert_eq!(h.query_all_by_label(UNSUPPORTED_PACKAGE.detail).count(), 1);
        assert!(h.query_by_label_contains("audio_param").is_none());
    }

    #[test]
    fn the_rail_names_the_demos_steps_and_their_status_lines() {
        assert_eq!(
            Step::ALL.map(step_name),
            ["Fallout 3", "TTW file", "Install", "Done"]
        );
        assert_eq!(note_words(StepNote::Percent(42)), "42 %");
        assert_eq!(note_words(StepNote::Found), "Found");
        assert_eq!(note_words(StepNote::UpToDate), "Up to date");
        assert_eq!(note_words(StepNote::Waiting), "Waiting");
    }

    #[test]
    fn the_flow_is_titled_and_stepped_like_the_demo() {
        assert_eq!(
            Ttw::with(State::default()).title(),
            "Add Tale of Two Wastelands"
        );
        assert_eq!(MINUTES_LEFT.replace("{m}", "14"), "about 14 min left");
        let page = Ttw::with(installing(36, Some(100)));
        assert_eq!(page.minutes_left(0.36), None, "no estimate before it ran");
        assert_eq!(minutes_left(0.36, 2.0), None, "none before it ran a while");
        assert_eq!(minutes_left(0.5, 60.0), Some(1));
        assert_eq!(minutes_left(0.25, 600.0), Some(30));
    }

    #[test]
    fn the_install_step_has_three_rows_and_none_of_the_old_text() {
        use egui_kittest::kittest::Queryable;
        let page = fixtures()
            .into_iter()
            .find(|f| f.name == "install-space")
            .unwrap();
        let mut h = harness(page, std::sync::Arc::new(Recording::default()));
        until_label(&mut h, FACT_SPACE);
        for label in [FACT_SPACE, FACT_TIME, FACT_AS] {
            h.get_by_label(label);
        }
        assert!(h.query_by_label_contains("To continue").is_none());
        assert!(h.query_by_label_contains("Checks").is_none());
    }

    #[test]
    fn the_header_follows_the_flow() {
        assert_eq!(Ttw::with(State::default()).state_line(), STATE_NO_INSTANCE);
        let s = at(Step::Fallout3, sources(None, None));
        assert_eq!(Ttw::with(s).state_line(), "Step 1 of 4");
        assert_eq!(
            Ttw::with(installing(12, Some(48))).state_line(),
            "Step 3 of 4"
        );
        let mut done = installing(1, Some(1));
        let _ = done.installed(
            Report::of(Status::Success, false),
            problem(&INSTALL_FAILED, ""),
        );
        assert_eq!(Ttw::with(done).state_line(), "Step 4 of 4");
        assert_eq!(percent(2.0), 100);
        assert_eq!(phase_words("something new"), PHASE_WORKING);
        assert_eq!(phase_words(""), PHASE_STARTING);
    }

    /// Runs frames until `label` shows, up to ten seconds. The install step shows its rows and the notices only once the
    /// check it runs on a worker thread has answered, so a fixed number of frames races that answer on a busy runner.
    fn until_label(h: &mut egui_kittest::Harness<'static, crate::shell::App>, label: &str) {
        use egui_kittest::kittest::Queryable;
        let start = std::time::Instant::now();
        while h.query_by_label(label).is_none() {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(10),
                "waited for {label}"
            );
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// The commands the page ran that are not reads of the Mods list: the Mods page reads its list in the background,
    /// whichever page is open (`mods unlisted`, `addons list`), so those are no step of the TTW flow.
    fn not_list_reads(calls: &std::sync::Mutex<Vec<Vec<String>>>) -> Vec<Vec<String>> {
        calls
            .lock()
            .unwrap()
            .iter()
            // The pages' own lists, and the shell's read of the Profile's versions (the changes bar).
            .filter(|c| {
                !matches!(
                    c.first().map(String::as_str),
                    Some("addons" | "mods" | "versions")
                )
            })
            .cloned()
            .collect()
    }

    /// Answers `raul config set` as the contract does and records every command.
    #[derive(Default)]
    struct Recording {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            let value = args.get(3).cloned().unwrap_or_default();
            Ok(Output {
                code: Some(0),
                stdout: format!(
                    r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"ttw.package","value":"{value}","read_only":false}}],"error":null}}"#
                ),
                stderr: String::new(),
            })
        }
    }

    /// Answers `raul config set` with a refusal, as the contract does, and records every command.
    #[derive(Default)]
    struct Refusing {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for Refusing {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            Ok(Output {
                code: Some(1),
                stdout: concat!(
                    r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"#,
                    r#""error":{"code":"invalid_value","key":"ttw.package","message":"the package is not a TTW installer"}}"#,
                )
                .to_owned(),
                stderr: String::new(),
            })
        }
    }

    /// A fake Downloads folder with one package in it, and the recorder of the commands the page runs.
    fn fake_downloads(label: &str) -> (std::path::PathBuf, std::sync::Arc<Recording>) {
        let root =
            std::env::temp_dir().join(format!("raul-ttw-gui-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("unpacked")).unwrap();
        std::fs::write(root.join("notes.txt"), b"not a package").unwrap();
        // A package-shaped file: the search skips a file that is too small or does not start like a package.
        let mut body = vec![0u8; 1_000_000];
        body[..4].copy_from_slice(b"BSA\0");
        std::fs::write(root.join("unpacked/TTW_3.4.0.mpi"), body).unwrap();
        (root, std::sync::Arc::new(Recording::default()))
    }

    fn harness<E>(
        fixture: Fixture,
        exec: std::sync::Arc<E>,
    ) -> egui_kittest::Harness<'static, crate::shell::App>
    where
        E: raul_ui_service::Exec + Send + Sync + 'static,
    {
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(exec).scripted(&[
                "config-list",
                "config-get",
                "config-set",
                "config-unset",
            ]),
        );
        egui_kittest::Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    #[test]
    fn a_watched_download_is_used_only_once_it_has_stopped_growing() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("watch");
        let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
        let file = downloads.join("TTW_9.9.9.mpi");
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        assert_eq!(not_list_reads(&exec.calls), Vec::<Vec<String>>::new());
        h.get_by_label(WATCH).click();
        h.run_steps(2);
        // A download that grows: package-shaped from the first bytes, a megabyte only at the end.
        let writer = {
            let file = file.clone();
            std::thread::spawn(move || {
                let mut body = vec![0u8; 400_000];
                body[..4].copy_from_slice(b"BSA\0");
                for extra in [0usize, 300_000, 300_000] {
                    body.extend(std::iter::repeat_n(1u8, extra));
                    std::fs::write(&file, &body).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(800));
                }
            })
        };
        std::thread::sleep(std::time::Duration::from_millis(1500));
        h.run_steps(2);
        assert!(
            not_list_reads(&exec.calls).is_empty(),
            "a file that is still growing is not used"
        );
        let want = file.display().to_string();
        let mut asked = false;
        for _ in 0..1000 {
            h.run_steps(2);
            asked = h
                .query_by_label(&WATCH_ASK.replace("{file}", "TTW_9.9.9.mpi"))
                .is_some();
            if asked {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        writer.join().unwrap();
        assert!(asked, "the package that arrived is offered");
        assert!(
            not_list_reads(&exec.calls).is_empty(),
            "and nothing is saved before Use"
        );
        h.get_by_label(USE).click();
        let mut used = false;
        for _ in 0..1000 {
            h.run_steps(2);
            used = not_list_reads(&exec.calls)
                .iter()
                .any(|c| c.get(2).map(String::as_str) == Some("ttw.package") && c.contains(&want));
            if used {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(used, "the package that arrived is saved and used");
        let _ = std::fs::remove_dir_all(&downloads);
    }

    #[test]
    fn a_download_archive_that_arrives_is_used_as_it_is_and_a_newer_patch_archive_is_not() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("archive");
        let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
        let mut package = vec![0u8; 4096];
        package[..4].copy_from_slice(b"BSA\0");
        let real = nvmod_testkit::ZipBuilder::new()
            .file("Tale of Two Wastelands 3.4.mpi", &package)
            .file("TTW_Installer.exe", b"MZ made-up")
            .bytes();
        let patch = nvmod_testkit::ZipBuilder::new()
            .file("YUPTTW.esm", b"TES4")
            .bytes();
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        h.get_by_label(WATCH).click();
        h.run_steps(2);
        let real_path = downloads.join("Tale of Two Wastelands 3.4-133-[mod.pub].zip");
        std::fs::write(&real_path, real).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1200));
        std::fs::write(downloads.join("YUPTTW 13.9.1-1234.zip"), patch).unwrap();
        let want = real_path.display().to_string();
        let mut asked = false;
        for _ in 0..1000 {
            h.run_steps(2);
            asked = h
                .query_by_label(
                    &WATCH_ASK.replace("{file}", "Tale of Two Wastelands 3.4-133-[mod.pub].zip"),
                )
                .is_some();
            if asked {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(asked, "the download itself is offered");
        h.get_by_label(USE).click();
        let mut used = false;
        for _ in 0..1000 {
            h.run_steps(2);
            used = not_list_reads(&exec.calls)
                .iter()
                .any(|c| c.get(2).map(String::as_str) == Some("ttw.package") && c.contains(&want));
            if used {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(used, "the download itself is saved and used");
    }

    /// The watch asks before it saves what it found (B36): Ignore saves nothing and keeps looking, and a newer file
    /// is offered in its place.
    #[test]
    fn an_ignored_download_is_not_saved_and_the_watch_keeps_looking() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("ignored");
        let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        h.get_by_label(WATCH).click();
        h.run_steps(2);
        let mut body = vec![0u8; 1_000_000];
        body[..4].copy_from_slice(b"BSA\0");
        std::fs::write(downloads.join("TTW_3.4.0.mpi"), &body).unwrap();
        let ask = |name: &str| format!("Found {name}. Use this file?");
        let mut asked = false;
        for _ in 0..1000 {
            h.run_steps(2);
            asked = h.query_by_label(&ask("TTW_3.4.0.mpi")).is_some();
            if asked {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(asked, "the watch asks before it saves");
        assert!(
            h.query_by_label("Use").is_some() && h.query_by_label("Ignore").is_some(),
            "the ask offers Use and Ignore"
        );
        assert!(
            not_list_reads(&exec.calls).is_empty(),
            "nothing is saved before Use"
        );
        h.get_by_label("Ignore").click();
        h.run_steps(2);
        assert!(
            h.query_by_label(&ask("TTW_3.4.0.mpi")).is_none(),
            "the ask is gone"
        );
        assert!(
            not_list_reads(&exec.calls).is_empty(),
            "Ignore saves nothing, and does not use the file"
        );
        assert!(
            h.query_by_label(STOP_WATCH).is_some(),
            "the watch keeps looking"
        );
        // The file it ignored is not offered again; a newer one is.
        std::fs::write(downloads.join("TTW_9.9.9.mpi"), &body).unwrap();
        let mut newer = false;
        for _ in 0..1000 {
            h.run_steps(2);
            newer = h.query_by_label(&ask("TTW_9.9.9.mpi")).is_some();
            if newer {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(newer, "the watch keeps looking and offers the newer file");
        assert!(
            not_list_reads(&exec.calls).is_empty(),
            "and saves nothing until Use"
        );
        let _ = std::fs::remove_dir_all(&downloads);
    }

    #[test]
    fn find_it_for_me_also_looks_in_the_folder_next_to_the_fallout_3_folder() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("settings");
        let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
        let games = downloads.join("games");
        std::fs::create_dir_all(&games).unwrap();
        let mut body = vec![0u8; 1_000_000];
        body[..4].copy_from_slice(b"BSA\0");
        std::fs::write(games.join("TTW_7.mpi"), body).unwrap();
        let fallout3 = games.join("Fallout 3 goty").display().to_string();
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(&fallout3), None)))
                        .looking_in(downloads.join("empty")),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec,
        );
        h.run();
        h.get_by_label(FIND_IT).click();
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label(FOUND).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.query_by_label(FOUND).is_some(), "the found state");
        assert!(h.query_by_label_contains("TTW_7.mpi").is_some());
        let _ = std::fs::remove_dir_all(&downloads);
    }

    #[test]
    fn find_it_for_me_looks_in_the_downloads_and_the_desktop_of_the_home_folder_of_the_window() {
        use egui_kittest::kittest::Queryable;
        for folder in ["Downloads", "Desktop"] {
            let home = nvmod_testkit::TempDir::new("ttw-home");
            let file = home.path().join(folder).join("TTW_3.4.0.mpi");
            std::fs::create_dir_all(home.path().join(folder)).unwrap();
            let mut body = vec![0u8; 1_000_000];
            body[..4].copy_from_slice(b"BSA\0");
            std::fs::write(&file, body).unwrap();
            let mut h = harness(
                Fixture {
                    page: Box::new(Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))),
                    ..fixture("fallout3-missing", State::default())
                },
                std::sync::Arc::new(Recording::default()),
            );
            h.state_mut().shell_mut().home = Some(home.path().to_path_buf());
            h.run();
            h.get_by_label(FIND_IT).click();
            for _ in 0..300 {
                h.run_steps(2);
                if h.query_by_label(FOUND).is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert!(
                h.query_by_label_contains(&file.display().to_string())
                    .is_some(),
                "the file in {folder} is named"
            );
        }
    }

    #[test]
    fn find_it_for_me_shows_the_package_it_found_and_use_this_file_saves_it() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("found");
        let file = downloads
            .join("unpacked")
            .join("TTW_3.4.0.mpi")
            .display()
            .to_string();
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        h.get_by_label(FIND_IT).click();
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label(FOUND).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.query_by_label(FOUND).is_some(), "the found state");
        assert!(
            h.query_by_label_contains(&file).is_some(),
            "the file it found is named"
        );
        assert!(
            h.query_by_label_contains("1 MB").is_some(),
            "and so is its size"
        );
        h.get_by_label(USE_THIS).click();
        for _ in 0..100 {
            if !not_list_reads(&exec.calls).is_empty() {
                break;
            }
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            not_list_reads(&exec.calls).first().cloned(),
            Some(
                ["config", "set", "ttw.package", file.as_str(), "--json"]
                    .map(String::from)
                    .to_vec()
            )
        );
        let _ = std::fs::remove_dir_all(&downloads);
    }

    #[test]
    fn a_refused_save_says_so_and_does_not_use_the_file() {
        use egui_kittest::kittest::Queryable;
        let (downloads, _) = fake_downloads("refused");
        let file = downloads
            .join("unpacked")
            .join("TTW_3.4.0.mpi")
            .display()
            .to_string();
        let exec = std::sync::Arc::new(Refusing::default());
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        h.get_by_label(FIND_IT).click();
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label(FOUND).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.query_by_label(FOUND).is_some(), "the found state");
        h.get_by_label(USE_THIS).click();
        for _ in 0..100 {
            if !not_list_reads(&exec.calls).is_empty() {
                break;
            }
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            not_list_reads(&exec.calls).first().cloned(),
            Some(
                ["config", "set", "ttw.package", file.as_str(), "--json"]
                    .map(String::from)
                    .to_vec()
            )
        );
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label(PACKAGE_NOT_SAVED.what).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            h.query_by_label(PACKAGE_NOT_SAVED.what).is_some(),
            "the save failure is shown"
        );
        assert!(
            h.query_by_label(NO_PACKAGE).is_some(),
            "the file is not used"
        );
        let _ = std::fs::remove_dir_all(&downloads);
    }

    #[test]
    fn browse_on_the_fallout_3_step_takes_a_typed_folder_and_saves_it() {
        use egui_kittest::kittest::Queryable;
        let exec = std::sync::Arc::new(Recording::default());
        let mut h = harness(
            Fixture {
                page: Box::new(Ttw::with(at(Step::Fallout3, sources(None, Some(PACKAGE))))),
                ..fixture("fallout3-missing", State::default())
            },
            exec.clone(),
        );
        h.run();
        assert!(h.query_by_label(NO_FALLOUT3).is_some());
        h.get_by_label(BROWSE).click();
        h.run();
        let field = h.get_by_role(eframe::egui::accesskit::Role::TextInput);
        field.click();
        h.run();
        h.get_by_role(eframe::egui::accesskit::Role::TextInput)
            .type_text("/games/Fallout 3");
        h.run_steps(3);
        h.get_by_label(USE_FOLDER).click();
        for _ in 0..100 {
            if !not_list_reads(&exec.calls).is_empty() {
                break;
            }
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            not_list_reads(&exec.calls).first().cloned(),
            Some(
                [
                    "config",
                    "set",
                    "game.fallout3",
                    "/games/Fallout 3",
                    "--json"
                ]
                .map(String::from)
                .to_vec()
            )
        );
    }

    #[test]
    fn browse_opens_the_dialog_when_one_can_open_and_saves_the_folder_it_gives() {
        use crate::picker::{Picker, Reply, fake::Answers};
        use egui_kittest::kittest::Queryable;
        let exec = std::sync::Arc::new(Recording::default());
        let mut fixture = Fixture {
            page: Box::new(Ttw::with(at(Step::Fallout3, sources(None, Some(PACKAGE))))),
            ..fixture("fallout3-missing", State::default())
        };
        fixture.shell.picker = Picker::with(std::sync::Arc::new(Answers::new(Reply::Chosen(
            "/games/Fallout 3".into(),
        ))));
        let mut h = harness(fixture, exec.clone());
        h.run();
        h.get_by_label(BROWSE).click();
        for _ in 0..100 {
            h.run_steps(2);
            if !not_list_reads(&exec.calls).is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let calls = not_list_reads(&exec.calls).clone();
        assert_eq!(
            calls[0][..4],
            ["config", "set", "game.fallout3", "/games/Fallout 3"]
        );
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::TextInput)
                .is_none(),
            "no typed field when the dialog opened"
        );
    }

    #[test]
    fn a_dialog_that_cannot_open_shows_the_typed_path_and_cancel_changes_nothing() {
        use crate::picker::{Picker, Reply, fake::Answers};
        use egui_kittest::kittest::Queryable;
        for (picker, typed) in [
            (Answers::failing_at_the_click(), true),
            (Answers::new(Reply::Cancelled), false),
        ] {
            let exec = std::sync::Arc::new(Recording::default());
            let mut fixture = Fixture {
                page: Box::new(Ttw::with(at(Step::Fallout3, sources(None, Some(PACKAGE))))),
                ..fixture("fallout3-missing", State::default())
            };
            fixture.shell.picker = Picker::with(std::sync::Arc::new(picker));
            let mut h = harness(fixture, exec.clone());
            h.run();
            h.get_by_label(BROWSE).click();
            crate::picker::fake::until_answered(|| {
                h.run_steps(1);
                h.state_mut().shell_mut().picker.is_open()
            });
            h.run_steps(4);
            let field = h
                .query_by_role(eframe::egui::accesskit::Role::TextInput)
                .is_some();
            assert_eq!(field, typed);
            assert_eq!(not_list_reads(&exec.calls), Vec::<Vec<String>>::new());
        }
    }

    #[test]
    fn a_dialog_answered_after_the_ttw_page_was_left_is_dropped_and_blocks_nothing() {
        use crate::picker::{Picker, Reply, fake::Answers};
        use egui_kittest::kittest::Queryable;
        use raul_ui_model::pages::{PageId, View};
        let exec = std::sync::Arc::new(Recording::default());
        let backend = std::sync::Arc::new(Answers::held(Reply::Chosen("/late/fo3".into())));
        let mut fixture = Fixture {
            page: Box::new(Ttw::with(at(Step::Fallout3, sources(None, Some(PACKAGE))))),
            ..fixture("fallout3-missing", State::default())
        };
        fixture.shell.picker = Picker::with(backend.clone());
        let mut h = harness(fixture, exec.clone());
        h.run();
        h.get_by_label(BROWSE).click();
        h.run_steps(4);
        h.state_mut().open(View::Page(PageId::Versions));
        h.run_steps(4);
        assert!(
            h.state_mut().shell_mut().picker.is_open(),
            "still open: it blocks a second one"
        );
        backend.release();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        h.run_steps(4);
        assert!(!h.state_mut().shell_mut().picker.is_open());
        h.state_mut()
            .open(View::Flow(raul_ui_model::pages::Flow::Ttw));
        h.run_steps(8);
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(1).is_some_and(|w| w == "set")),
            "the old answer is not applied later"
        );
    }

    #[test]
    fn find_it_for_me_says_where_it_looked_when_there_is_no_package() {
        use egui_kittest::kittest::Queryable;
        let empty = std::env::temp_dir().join(format!("raul-ttw-gui-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        let exec = std::sync::Arc::new(Recording::default());
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(empty.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec,
        );
        h.run();
        h.get_by_label(FIND_IT).click();
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label(NOT_FOUND).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(h.query_by_label(NOT_FOUND).is_some(), "the not found state");
        assert!(
            h.query_by_label_contains(&empty.display().to_string())
                .is_some(),
            "it says where it looked"
        );
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[test]
    fn the_action_bar_has_a_close_before_the_sources_are_there() {
        use egui_kittest::kittest::Queryable;
        for name in ["loading", "unreadable"] {
            let page = fixtures()
                .into_iter()
                .find(|f| f.name == name)
                .unwrap_or_else(|| panic!("the {name} fixture"));
            let mut h = harness(page, std::sync::Arc::new(Recording::default()));
            // Fixed frames: the loading state's spinner turns for as long as it shows, as the demo's `.spin`, so
            // the window never settles.
            h.run_steps(4);
            assert!(
                h.query_by_label(CLOSE).is_some(),
                "{name}: the flow has a way out"
            );
        }
    }

    #[test]
    fn a_search_that_ends_without_an_answer_is_not_looked_for_forever() {
        let mut page = Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)));
        let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, Option<PackageInfo>)>();
        drop(tx);
        page.search = Some(rx);
        page.searching_in = Some(PathBuf::from(DOWNLOADS));
        page.take_search();
        assert_eq!(
            page.state.found,
            Found::NotFound {
                folder: DOWNLOADS.to_owned()
            },
            "a search thread that died counts as nothing found"
        );
        assert!(page.search.is_none());
    }

    /// A watch whose thread is gone (it died) is not waited for either: the row stops saying the folder is watched
    /// (B38's rule, for the watch).
    #[test]
    fn a_watch_that_ends_without_an_answer_is_not_waited_for_forever() {
        let mut page = Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)));
        let (tx, rx) = std::sync::mpsc::channel::<PackageInfo>();
        drop(tx);
        page.watch = Some(Watch {
            stop: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            found: rx,
        });
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        let mut jobs = crate::jobs::Jobs::new(std::sync::Arc::new(Recording::default()));
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.take_watch(&mut cx);
        assert!(page.watch.is_none(), "the dead watch is dropped");
        assert!(
            !page.state.busy(),
            "nothing is on its way, so the row is not waiting"
        );
    }

    #[test]
    fn a_failed_refresh_of_the_sources_says_so_and_keeps_the_old_ones() {
        struct Failing;
        impl raul_ui_service::Exec for Failing {
            fn run(&self, _: &[String]) -> Result<Output, String> {
                Err("no raul".into())
            }
        }
        let mut jobs =
            crate::jobs::Jobs::new(std::sync::Arc::new(Failing)).scripted(&["config-list"]);
        let mut page = Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), Some(PACKAGE))));
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.run(&mut cx, Job::Refresh);
        }
        assert!(jobs.wait_all(std::time::Duration::from_millis(500)));
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.take_answers(&mut cx);
        }
        assert_eq!(
            page.state
                .sources
                .ready()
                .and_then(|s| s.package.as_deref()),
            Some(PACKAGE),
            "the flow keeps the sources it has"
        );
        assert_eq!(page.state.step, Step::TtwFile);
        assert!(page.refresh_failed.is_some(), "the failure is remembered");
    }

    #[test]
    fn the_low_space_notice_offers_to_change_the_storage_folder() {
        use egui_kittest::kittest::Queryable;
        let page = fixtures()
            .into_iter()
            .find(|f| f.name == "install-space-short")
            .expect("the short-space fixture");
        let mut h = harness(page, std::sync::Arc::new(Recording::default()));
        until_label(&mut h, SPACE_TITLE);
        h.get_by_label(SPACE_TITLE);
        h.get_by_label(CHANGE_STORAGE).click();
        h.run_steps(4);
        assert_eq!(
            h.state_mut().view(),
            View::Page(PageId::Settings),
            "the notice leads to the storage folder"
        );
    }

    /// A phase without a total slides the bar; one with a total fills it (B25).
    #[test]
    fn a_phase_without_a_total_shows_a_sliding_bar() {
        use egui_kittest::kittest::{NodeT, Queryable};
        for (total, known) in [(None, false), (Some(10), true)] {
            let mut h = harness(
                Fixture {
                    page: Box::new(Ttw::with(installing(5, total))),
                    ..fixture("fallout3-missing", State::default())
                },
                std::sync::Arc::new(Recording::default()),
            );
            // Fixed frames: the sliding bar asks for frames for as long as it shows.
            h.run_steps(4);
            let bar = h.get_by_role(eframe::egui::accesskit::Role::ProgressIndicator);
            assert_eq!(
                bar.accesskit_node().numeric_value().is_some(),
                known,
                "total {total:?}"
            );
        }
    }

    /// The low-space notice has both of the demo's buttons; "Free up space…" opens the download cache (B28).
    #[test]
    fn the_low_space_notice_offers_to_free_up_space() {
        use egui_kittest::kittest::Queryable;
        let page = fixtures()
            .into_iter()
            .find(|f| f.name == "install-space-short")
            .expect("the short-space fixture");
        let mut h = harness(page, std::sync::Arc::new(Recording::default()));
        until_label(&mut h, FREE_SPACE);
        let free = h.get_by_label(FREE_SPACE).rect();
        let storage = h.get_by_label(CHANGE_STORAGE).rect();
        assert!(free.right() <= storage.left(), "in the demo's order");
        h.get_by_label(FREE_SPACE).click();
        h.step();
        let opened = h
            .output()
            .platform_output
            .commands
            .iter()
            .find_map(|c| match c {
                eframe::egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                _ => None,
            });
        assert_eq!(opened, Some(format!("file://{INSTANCE}/downloads")));
    }

    /// The watch ends in [`Page::background`] as soon as the flow was not drawn since the last call (B36).
    #[test]
    fn the_watch_stops_in_the_background_once_the_flow_is_not_drawn() {
        let mut page = Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)));
        let (_tx, rx) = std::sync::mpsc::channel::<PackageInfo>();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        page.watch = Some(Watch {
            stop: stop.clone(),
            found: rx,
        });
        page.offered = Some(PackageInfo {
            path: "TTW_9.9.9.mpi".into(),
            size: 1_000_000,
            needed_bytes: None,
        });
        page.drawn = true;
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        let mut jobs = crate::jobs::Jobs::new(std::sync::Arc::new(Recording::default()));
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.background(&mut cx);
        assert!(page.watch.is_some(), "the flow is on the screen");
        page.background(&mut cx);
        assert!(page.watch.is_none(), "the flow was left");
        assert!(
            page.offered.is_none(),
            "and what the watch found is no longer offered"
        );
        assert!(
            stop.load(std::sync::atomic::Ordering::SeqCst),
            "the thread that polls the folder is told to end"
        );
    }

    #[test]
    fn leaving_the_flow_stops_the_watch_of_the_downloads_folder() {
        use egui_kittest::kittest::Queryable;
        let (downloads, exec) = fake_downloads("leave");
        let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
        let mut h = harness(
            Fixture {
                page: Box::new(
                    Ttw::with(at(Step::TtwFile, sources(Some(FALLOUT3), None)))
                        .looking_in(downloads.clone()),
                ),
                ..fixture("fallout3-missing", State::default())
            },
            exec,
        );
        h.run();
        h.get_by_label(WATCH).click();
        h.run_steps(2);
        assert!(h.query_by_label(STATUS_WAITING).is_some(), "the watch runs");
        h.state_mut().open(View::Page(PageId::Home));
        h.run_steps(6);
        h.state_mut().open(View::Flow(Flow::Ttw));
        h.run_steps(4);
        assert!(
            h.query_by_label(STATUS_WAITING).is_none(),
            "the watch stopped while another page was shown"
        );
        assert!(h.query_by_label(STATUS_NOT_FOUND).is_some());
        let _ = std::fs::remove_dir_all(&downloads);
    }
}

#[cfg(test)]
mod redirected_tests {
    use super::*;

    #[test]
    fn the_installers_redirected_files_are_read_from_its_result() {
        let doc = serde_json::json!({
            "redirected_total": 150,
            "redirected": [
                {"step": "asset", "location": "FNV Root", "target": "/g/Data/a.bsa", "written_to": "_ttwright_game_root/a.bsa"}
            ]
        });
        let (total, listed) = redirected_of(Some(&doc));
        assert_eq!(total, 150);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].location, "FNV Root");
        assert_eq!(redirected_of(None), (0, Vec::new()));
        assert_eq!(redirected_of(Some(&serde_json::json!({}))), (0, Vec::new()));
    }

    #[test]
    fn a_result_with_redirected_files_has_the_note_and_the_list_and_one_without_has_neither() {
        let plain = Report::of(Status::Success, false);
        assert!(redirected_note(&plain).is_none());
        let report = Report {
            redirected_total: 3,
            redirected: vec![Redirected {
                location: "FNV Root".into(),
                target: "/g/a.bsa".into(),
                written_to: "_ttwright_game_root/a.bsa".into(),
            }],
            ..plain
        };
        let (line, list) = redirected_note(&report).unwrap();
        assert!(line.starts_with("3 files"), "{line}");
        assert!(line.contains("_ttwright_game_root"));
        assert!(
            list.contains("FNV Root: /g/a.bsa -> _ttwright_game_root/a.bsa"),
            "{list}"
        );
        assert!(list.contains("2 more not listed"), "{list}");
    }
}
