// SPDX-License-Identifier: GPL-3.0-only
//! The TTW page (`TtwPage.vue`, with `TtwInstall.vue` as its body): the Fallout 3 folder, the TTW installer file and
//! the TTW row with its Install button, on one page, drawn from the `ui` components.
//!
//! Every step is a `raul` command from the registry. The sources come from `raul config list`; setting the Fallout 3
//! folder and the TTW file is `raul config set`. Install first runs the checks (`raul ttw --dry-run`: the package is
//! read and both game copies are checked, and nothing is written) and, when they pass, `raul ttw` as a job: its
//! progress shows with a percentage, it keeps going when the page is left, and Cancel stops it. A failed or cancelled
//! run leaves the Instance as it was; Resume continues a stopped one with `--resume`. Done shows the Mod that was
//! added.

mod slots;
mod view;

#[cfg(test)]
mod tests;

use self::view::{Act, Inputs, Snapshot};
use super::shared::{Pending, Visits, read_config, report_of, start};
use super::{Fixture, Page, PageCx, ShellState};
use crate::catalogue::ErrorText;
use crate::picker::{Ask, Reply};
use eframe::egui;
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::load_order::Problem;
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::settings::{Answer, Command, Fetch, Key};
use raul_ui_model::pages::setup::{detect_command, parse_detect};
use raul_ui_model::pages::ttw::{
    DOWNLOAD_URL, Found, PackageInfo, Progress, Redirected, Report, Settling, Sources, State,
    check_command, default_downloads, free_bytes_of, install_command, space_command,
};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::Output;
use raul_ui_service::download;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    INSTALL_JOB = "Installing Tale of Two Wastelands";
    STATE_NO_INSTANCE = "No Instance yet";
    NO_INSTANCE = "TTW goes into the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    READING = "Reading the sources from the configuration";
    FALLOUT3_LABEL = "Fallout 3 · Game of the Year Edition, any drive";
    FALLOUT3_FOUND = "Found the Fallout 3 folder";
    FALLOUT3_FAIL = "Not found. Browse for the Fallout 3 folder.";
    PLACE_STEAM = "Steam libraries";
    PLACE_GOG = "GOG Galaxy";
    PLACE_EPIC = "Epic Games";
    PLACE_DRIVES = "other folders on your drives";
    FILE_LABEL = "TTW installer · from the TTW site, free";
    FILE_FOUND = "Found the TTW installer file";
    FILE_FAIL = "Not found. Download it from the TTW site.";
    FILE_WATCHING = "Watching Downloads for the file…";
    PLACE_DOWNLOADS = "Downloads";
    PLACE_DESKTOP = "Desktop";
    PLACE_SETTINGS = "the folders next to your Fallout 3 folder";
    GET_FILE = "Get the file";
    BROWSE_FILE = "Browse for the file";
    FOUND = "Found the newest TTW package in your Downloads folder:";
    USE_THIS = "Use this file";
    WATCH_ASK = "Found {file}. Use this file?";
    USE = "Use";
    IGNORE = "Ignore";
    NOT_FOUND = "No TTW package in your Downloads folder or in the folders inside it. Download it, then find it again.";
    LOOKED_IN = "Looked in";
    PACKAGE_SAVED = "TTW package saved.";
    FALLOUT3_SAVED = "Fallout 3 folder saved.";
    REDIRECTED = "{n} files meant for a place outside the Mod, such as the game folder, were put in the folder {folder} inside the Mod instead: the installer never writes outside its destination.";
    TITLE = "Install Tale of Two Wastelands";
    ROW_NAME = "Tale of Two Wastelands";
    ROW_SUB = "Fallout 3 inside New Vegas · about {gb} GB · most of an hour";
    NOT_INSTALLED = "Not installed";
    STATUS_INSTALLING = "Installing";
    STATUS_CANCELLING = "Cancelling";
    STATUS_INSTALLED = "Installed";
    CHECKING_STATUS = "Checking the files";
    SPACE_SHORT_NOTICE = "Not enough space: TTW needs {need} GB, the storage has {free} GB free.";
    SPACE_BODY = "Free some space or move the Toolbox storage.";
    SPACE_UNKNOWN = "The free space could not be read. Make sure {need} GB are free.";
    FREE_SPACE = "Free up space…";
    CHANGE_STORAGE = "Change storage";
    DONE_TITLE = "Tale of Two Wastelands is in your mods";
    DONE_BODY = "Enable or disable it per profile in Installed.";
    REFRESH_FAILED = "The sources could not be read again; what is shown may be out of date.";
    CHECK_AGAIN = "Check again";
    CLOSE = "Close";
    INSTALL = "Install";
    RESUME = "Resume";
    TRY_AGAIN = "Try again";
    CANCEL = "Cancel";
    DONE = "Done";
    INSTALLED_STATUS = "TTW installed.";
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

/// The folder inside the Mod where the installer puts what the package meant for a place outside it.
const REDIRECTED_FOLDER: &str = "_ttwright_game_root";

/// What the copied details say was being done.
const REDIRECTED_DOING: &str = "Installing Tale of Two Wastelands";

const WATCH_EVERY: Duration = if cfg!(test) {
    Duration::from_millis(10)
} else {
    Duration::from_secs(1)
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
    started: Option<Instant>,
    /// Why the package found was not saved.
    save_failed: Option<String>,
    /// The package the flow had before the one found was chosen: the wizard's and the sources', put back when the
    /// save is refused or fails.
    unsaved_from: Option<(Option<String>, Option<String>)>,
    /// A dialog could not open: the installer file's path is typed in instead.
    picker_failed: bool,
    /// The Fallout 3 folder being saved.
    saving_fallout3: Option<String>,
    /// Since when the search for the Fallout 3 folder (`raul detect`) runs.
    looking_fallout3: Option<Instant>,
    /// The search for the Fallout 3 folder ended with nothing.
    fallout3_missing: bool,
    /// Why the Fallout 3 folder was not found or not saved.
    fallout3_failed: Option<String>,
    /// Why the sources could not be read again; the flow keeps the ones it has.
    refresh_failed: Option<String>,
    /// Since when the search for the package runs.
    searching_since: Option<Instant>,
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

/// The places the search for the Fallout 3 folder looks in, one after the other.
const FALLOUT3_PLACES: [&str; 4] = [PLACE_STEAM, PLACE_GOG, PLACE_EPIC, PLACE_DRIVES];

/// The places the search for the installer file looks in, one after the other.
const FILE_PLACES: [&str; 3] = [PLACE_DOWNLOADS, PLACE_DESKTOP, PLACE_SETTINGS];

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
                self.looking_fallout3 = Some(Instant::now());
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
                    self.started = Some(Instant::now());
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
                        self.looking_fallout3 = None;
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
        self.searching_since = Some(Instant::now());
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

    /// Use after the watch found a package (B36): saves it as the TTW package.
    fn use_offered(&mut self, cx: &mut PageCx<'_>) {
        let Some(info) = self.offered.take() else {
            return;
        };
        let folder = info.path.parent().unwrap_or(Path::new("")).to_path_buf();
        self.state.searched_package(&folder, Some(&info));
        self.use_found(cx);
    }

    /// Ignore after the watch found a package: it stays where it is, and the watch keeps looking in the folders,
    /// without offering the same file again.
    fn ignore_offered(&mut self, cx: &PageCx<'_>) {
        let Some(info) = self.offered.take() else {
            return;
        };
        self.declined.insert(info.path, info.size);
        self.start_watch(cx);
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
        self.picker_failed = false;
        self.saving_fallout3 = None;
        self.looking_fallout3 = None;
        self.fallout3_missing = false;
        self.fallout3_failed = None;
        self.refresh_failed = None;
        self.searching_in = None;
        self.searching_since = None;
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
                    self.looking_fallout3 = None;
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
                    match super::shared::config_answer(&result) {
                        Ok(Answer::Entries(_)) => {
                            if let Some(folder) = folder {
                                self.state.use_fallout3(&folder);
                            }
                            self.picker_failed = false;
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
                Job::Check => {
                    let passed = match report_of(&result) {
                        Ok(r) => {
                            let cause = r.message.clone().unwrap_or_default();
                            let e = failure_of(r.status, &CHECK_FAILED);
                            self.state.checked(r, problem(e, cause))
                        }
                        Err(why) => self.state.check_failed(problem(&CHECK_FAILED, why)),
                    };
                    // The checks passed: the install itself goes on, as the one press of Install asked.
                    if passed.is_ok() && self.state.wizard.flow.can_apply() {
                        self.run(cx, Job::Install);
                    }
                    Ok(())
                }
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
                Job::Save => match super::shared::config_answer(&result) {
                    Ok(Answer::Refused(r)) => {
                        self.save_failed = Some(r.message.clone());
                        self.restore_unsaved();
                        Ok(())
                    }
                    Ok(Answer::Entries(_)) => {
                        self.unsaved_from = None;
                        self.picker_failed = false;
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

    /// Browse: the system dialog when one can open, else the field that takes the typed path.
    fn browse(&mut self, cx: &mut PageCx<'_>, key: Key, current: Option<&str>) {
        if !cx.shell.picker.available() {
            self.picker_failed = true;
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
            Ask::folder(FALLOUT3_LABEL, start)
        } else {
            Ask::file(FILE_LABEL, &["7z", "zip", "rar", "mpi", "ttw"], start)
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
                    let path = path.to_string_lossy();
                    if key == Key::Fallout3 {
                        self.save_fallout3(cx, &path);
                    } else {
                        self.save_package(cx, &path);
                    }
                }
                Some(Reply::Unavailable) => self.picker_failed = true,
                Some(Reply::Cancelled) | None => {}
            }
        }
    }

    /// The window's own work of a frame, before anything is drawn: answers of the jobs and the dialogs, the search
    /// and the watch, and the reads the page starts by itself.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        self.drawn = true;
        let back = self.visits.returned(ctx);
        self.take_search();
        self.take_watch(cx);
        self.follow_instance(cx);
        if !self.visits.loaded {
            self.visits.loaded = true;
            if self.state.sources == Fetch::Idle {
                self.run(cx, Job::Sources);
            }
        } else if back && self.state.sources.ready().is_some() && !self.state.busy() {
            // Shown again: the sources may have changed in Settings; the flow starts over only if they did. The
            // room may have changed too.
            self.run(cx, Job::Refresh);
            self.state.space = Fetch::Idle;
        }
        if back && self.state.finished_install() {
            // Shown again after an install: the Mod may have been removed since.
            self.run(cx, Job::Mods);
        }
        self.take_answers(cx);
        self.take_picked(cx);
        self.follow_install(cx);
        if self.state.instance.is_some()
            && self.state.sources.ready().is_some()
            && self.state.space == Fetch::Idle
            && !self.state.busy()
        {
            self.run(cx, Job::Space);
        }
        // The bar of a search of unknown length and the minutes left move with the clock.
        if self.looking_fallout3.is_some() || self.state.found == Found::Searching {
            ctx.request_repaint_after(Duration::from_millis(100));
        } else if self.install.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    /// What the page shows now.
    fn snapshot(&self, cx: &PageCx<'_>) -> Snapshot {
        let now = Instant::now();
        let since = |at: Option<Instant>| at.map(|at| now.saturating_duration_since(at));
        view::snapshot(&Inputs {
            state: &self.state,
            looking_fallout3: since(self.looking_fallout3),
            searching: since(self.searching_since),
            watching: self.watch.is_some() || self.offered.is_some(),
            typed_file: self.picker_failed || !cx.shell.picker.available(),
            offered: self.offered.as_ref(),
            fallout3_missing: self.fallout3_missing,
            fallout3_failed: self.fallout3_failed.as_deref(),
            save_failed: self.save_failed.as_deref(),
            refresh_failed: self.refresh_failed.as_deref(),
            running_for: since(self.started),
        })
    }

    /// Install: the checks first (`raul ttw --dry-run`); when they pass, the install itself.
    fn install(&mut self, cx: &mut PageCx<'_>) {
        if self.state.done() {
            self.state.again(false);
        }
        self.run(cx, Job::Check);
    }

    /// Resume: continues the run that stopped, without the checks, which it passed already.
    fn resume(&mut self, cx: &mut PageCx<'_>) {
        self.state.again(true);
        if self.state.resuming {
            self.run(cx, Job::Install);
        } else {
            self.run(cx, Job::Check);
        }
    }

    /// Opens `path` in the file manager: the folder itself, or the folder of a file.
    fn open_path(ctx: &egui::Context, path: &str, file: bool) {
        let path = Path::new(path);
        let folder = if file {
            path.parent().unwrap_or(path)
        } else {
            path
        };
        super::bug_report::open_folder(ctx, folder);
    }

    /// Does what the person did.
    fn apply(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, acts: Vec<Act>) {
        let sources = self.state.sources.ready().cloned().unwrap_or_default();
        for act in acts {
            match act {
                Act::CommitFallout3(path) => self.save_fallout3(cx, &path),
                Act::BrowseFallout3 => self.browse(cx, Key::Fallout3, sources.fallout3.as_deref()),
                Act::FindFallout3 => self.run(cx, Job::Detect),
                Act::OpenFallout3 => {
                    if let Some(path) = &sources.fallout3 {
                        Self::open_path(ctx, path, false);
                    }
                }
                Act::CommitFile(path) => self.save_package(cx, &path),
                Act::FindFile => self.find(cx),
                Act::BrowseFile => self.browse(cx, Key::TtwPackage, sources.package.as_deref()),
                Act::OpenFile => {
                    if let Some(path) = &sources.package {
                        Self::open_path(ctx, path, true);
                    }
                }
                Act::GetFile => {
                    ctx.open_url(egui::OpenUrl::new_tab(DOWNLOAD_URL));
                    // The file arrives in Downloads: watching for it starts with the person asking for it.
                    if sources.package.is_none() && self.watch.is_none() && self.offered.is_none() {
                        self.start_watch(cx);
                    }
                }
                Act::UseFound => self.use_found(cx),
                Act::UseOffered => self.use_offered(cx),
                Act::IgnoreOffered => self.ignore_offered(cx),
                Act::Install | Act::TryAgain => self.install(cx),
                Act::Resume => self.resume(cx),
                Act::Cancel => self.cancel(cx),
                Act::RetrySources => self.run(cx, Job::Sources),
                Act::ChangeStorage | Act::OpenSettings => {
                    cx.shell.go_to = Some(View::Page(PageId::Settings));
                }
                Act::FreeUp => {
                    if let Some(instance) = &self.state.instance {
                        super::bug_report::open_folder(
                            ctx,
                            &super::shared::download_cache(instance),
                        );
                    }
                }
                Act::Close => cx.shell.go_to = Some(View::Page(PageId::Mods)),
                Act::Done => cx.shell.go_to = Some(View::Page(PageId::Home)),
            }
        }
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Ttw,
    cx: &'a mut PageCx<'b>,
    snap: Snapshot,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let acts = slots::Acts::default();
        ui.push_id("ttw-bar", |ui| slots::bar(ui, &self.snap, &acts));
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let acts = slots::Acts::default();
        slots::body(ui, &self.snap, &acts);
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
    }

    fn over(&mut self, _ui: &mut egui::Ui) {}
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
        View::Flow(raul_ui_model::pages::Flow::Ttw)
    }

    fn title(&self) -> &'static str {
        TITLE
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

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        self.update(ui.ctx(), cx);
        let snap = self.snapshot(cx);
        Some(crate::shell::frame::show(
            ui,
            shell,
            &mut Slots {
                page: self,
                cx,
                snap,
            },
        ))
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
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

/// The flow with `sources` read and room for the install, as the page shows it when nothing runs.
fn at(sources: Sources) -> State {
    let mut s = State::new(Some(INSTANCE.to_owned()));
    s.sources_read(sources);
    s.space_read(120 * 1000 * 1000 * 1000);
    s
}

fn output_state() -> State {
    at(sources(Some(FALLOUT3), Some(PACKAGE)))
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
    let mut s = at(sources(Some(FALLOUT3), Some(PACKAGE)));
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
    let mut checking = at(sources(Some(FALLOUT3), Some(PACKAGE)));
    let _ = checking.checking();
    let mut check_failed = at(sources(Some(FALLOUT3), Some(PACKAGE)));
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
    let mut searching = at(sources(Some(FALLOUT3), None));
    searching.searching();
    let mut found = at(sources(Some(FALLOUT3), None));
    found.searched(
        std::path::Path::new(DOWNLOADS),
        Some(std::path::Path::new(PACKAGE)),
    );
    let mut not_found = at(sources(Some(FALLOUT3), None));
    not_found.searched(std::path::Path::new(DOWNLOADS), None);
    vec![
        Fixture {
            name: "no-instance",
            page: Box::new(Ttw::with(State::default())),
            shell: ShellState::default(),
        },
        fixture("loading", loading),
        fixture("unreadable", unreadable),
        fixture("fallout3-missing", at(sources(None, None))),
        fixture("fallout3-found", at(sources(Some(FALLOUT3), None))),
        fixture(
            "fallout3-long-text",
            at(sources(Some(long_path), Some(PACKAGE))),
        ),
        fixture("file-ready", at(sources(Some(FALLOUT3), Some(PACKAGE)))),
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
