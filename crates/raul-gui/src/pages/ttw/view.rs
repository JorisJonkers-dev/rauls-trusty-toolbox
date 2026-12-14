// SPDX-License-Identifier: GPL-3.0-only
//! What the TTW page shows, as plain data (`TtwPage.vue`, with `TtwInstall.vue` as its body): built from the page's
//! state once a frame, drawn by `slots.rs`, which answers with [`Act`]s. Nothing here draws, so the words of each
//! state, the rows, the progress and the notices are tested without a window.

use super::{
    CANCEL, CHANGE_STORAGE, CHECK_AGAIN, CHECKING_STATUS, CLOSE, DONE, DONE_BODY, DONE_TITLE,
    ERRORS, ErrorText, FALLOUT3_FAIL, FALLOUT3_FOUND, FALLOUT3_LABEL, FALLOUT3_NOT_FOUND,
    FALLOUT3_NOT_SAVED, FILE_FAIL, FILE_FOUND, FILE_LABEL, FILE_WATCHING, FOUND, FREE_SPACE,
    IGNORE, INSTALL_FAILED, LOOKED_IN, NO_INSTANCE, NOT_FOUND, NOT_INSTALLED, OPEN_SETTINGS,
    PACKAGE_NOT_SAVED, REDIRECTED, REDIRECTED_FOLDER, REFRESH_FAILED, RESUME, ROW_NAME, ROW_SUB,
    SOURCES_UNREADABLE, SPACE_BODY, SPACE_SHORT_NOTICE, SPACE_UNKNOWN, STATUS_CANCELLING,
    STATUS_INSTALLED, STATUS_INSTALLING, TRY_AGAIN, UNSUPPORTED_PACKAGE, USE, USE_THIS,
};
use crate::pages::shared::phase_words;
use crate::ui::button::Kind as ButtonKind;
use crate::ui::folder::State as FolderState;
use crate::ui::notice::Kind as NoticeKind;
use crate::ui::status::Kind as StatusKind;
use raul_ui_model::job::Outcome;
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::ttw::{Found, PackageInfo, Progress, Report, State};
use raul_ui_model::wizard::Step as FlowStep;
use std::fmt::Write as _;
use std::time::Duration;

/// The phases of the install's stream, in the order the work goes through them: the stages under the bar.
pub const PHASES: [&str; 5] = ["package", "assets", "archives", "post_install", "add_mod"];

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// A typed Fallout 3 folder, committed.
    CommitFallout3(String),
    /// Browse for the Fallout 3 folder.
    BrowseFallout3,
    /// Look for the Fallout 3 folder on this machine.
    FindFallout3,
    /// Show the Fallout 3 folder in the file manager.
    OpenFallout3,
    /// A typed path of the TTW installer file, committed.
    CommitFile(String),
    /// Look for the TTW installer file in the Downloads folder.
    FindFile,
    /// Browse for the TTW installer file.
    BrowseFile,
    /// Show the folder of the installer file in the file manager.
    OpenFile,
    /// Open the TTW site, and watch Downloads for the file.
    GetFile,
    /// Use the file the search found.
    UseFound,
    /// Use the file the watch found.
    UseOffered,
    /// Leave the file the watch found where it is.
    IgnoreOffered,
    /// Install (checks the files first).
    Install,
    /// Continue the run that stopped.
    Resume,
    /// Start again after a run that did not succeed.
    TryAgain,
    /// Cancel the install that runs.
    Cancel,
    /// Read the sources again.
    RetrySources,
    /// The storage folder is in Settings.
    ChangeStorage,
    /// Open the folder of the downloaded archives.
    FreeUp,
    /// Open Settings.
    OpenSettings,
    /// Close the page (to the installed mods).
    Close,
    /// Done: the install is in the mods; on to Home.
    Done,
}

/// A button in a card or the bar, with what a press does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Press {
    /// Its words.
    pub label: String,
    /// What a press does.
    pub act: Act,
    /// How loud it is.
    pub kind: ButtonKind,
}

impl Press {
    fn new(label: impl Into<String>, act: Act, kind: ButtonKind) -> Self {
        Self {
            label: label.into(),
            act,
            kind,
        }
    }
}

/// A notice (`UiNotice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeView {
    /// What it is about.
    pub kind: NoticeKind,
    /// The sentence.
    pub text: String,
    /// The line behind its Details link, or under it when it is inline.
    pub details: Option<String>,
    /// The details sit under the sentence.
    pub inline: bool,
    /// The icon turns: work goes on.
    pub spin: bool,
    /// The text "Copy details" puts on the clipboard, when the notice offers it.
    pub copy: Option<String>,
    /// The buttons at its end.
    pub action: Vec<Press>,
    /// The buttons of its Details dialog.
    pub more: Vec<Press>,
}

impl NoticeView {
    fn new(kind: NoticeKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            details: None,
            inline: false,
            spin: false,
            copy: None,
            action: Vec::new(),
            more: Vec::new(),
        }
    }

    fn inline(mut self) -> Self {
        self.inline = true;
        self
    }

    fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    fn copy(mut self, copy: impl Into<String>) -> Self {
        self.copy = Some(copy.into());
        self
    }

    fn action(mut self, press: Press) -> Self {
        self.action.push(press);
        self
    }

    fn more(mut self, press: Press) -> Self {
        self.more.push(press);
        self
    }
}

/// How the page bar reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The install runs: Cancel (`cancelling`: it was asked and takes a moment).
    Running {
        /// Cancel was pressed.
        cancelling: bool,
    },
    /// The Mod is in the Instance: Done.
    Installed,
    /// Anything else: Close.
    Idle,
}

/// One folder of the body (`UiFolder` with its `UiFindBar`).
#[derive(Debug, Clone, PartialEq)]
pub struct FolderView {
    /// What the field is named.
    pub label: &'static str,
    /// The path in the field; empty when there is none.
    pub path: String,
    /// How the folder is.
    pub state: FolderState,
    /// How far the search is (0 to 1), or none when none runs.
    pub p: Option<f32>,
    /// Where it was found, when it was.
    pub ok: Option<String>,
    /// What to do when it was not found.
    pub fail: String,
    /// The places the search looks in.
    pub places: Vec<&'static str>,
    /// The path is typed in (there is no dialog to pick it with); else the Toolbox decides and the field shows it.
    pub typed: bool,
    /// The notices under the field.
    pub notices: Vec<NoticeView>,
}

/// The progress of the install.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressView {
    /// How far, in percent; none when the phase has no total (the bar slides).
    pub pct: Option<f32>,
    /// The stage the work is in, from 0.
    pub stage: usize,
    /// The names of the stages.
    pub stages: Vec<&'static str>,
    /// The work is done: the bar keeps its place at the end.
    pub done: bool,
    /// The time left.
    pub right: String,
}

/// The TTW row (`UiRow` in `TtwInstall.vue`).
#[derive(Debug, Clone, PartialEq)]
pub struct RowView {
    /// Its name.
    pub name: &'static str,
    /// The line under it.
    pub sub: String,
    /// The kind and the words of its status.
    pub status: (StatusKind, &'static str),
    /// The button: Install, or what continues a run that stopped; none while it runs or after it.
    pub button: Option<ButtonView>,
}

/// The button of the row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonView {
    /// Its words.
    pub label: &'static str,
    /// What a press does.
    pub act: Act,
    /// It cannot be pressed now.
    pub dis: bool,
    /// It waits for work (the checks run).
    pub busy: bool,
}

/// What the body of the install shows.
#[derive(Debug, Clone, PartialEq)]
pub struct InstallView {
    /// The Fallout 3 folder.
    pub fallout3: FolderView,
    /// The TTW installer file.
    pub file: FolderView,
    /// Whether the file's search is a watch of Downloads.
    pub watching: bool,
    /// The TTW row.
    pub row: RowView,
    /// The progress, while the install runs and after it ended well.
    pub progress: Option<ProgressView>,
    /// What stands in the panel after the row: the problem, the space.
    pub inside: Vec<NoticeView>,
    /// What stands under the panel: the result, the note about redirected files.
    pub after: Vec<NoticeView>,
}

/// What the body shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// There is no Instance for TTW to go into.
    NoInstance(NoticeView),
    /// The sources are being read.
    Reading(NoticeView),
    /// The sources could not be read.
    Unreadable(NoticeView),
    /// The install.
    Install(Box<InstallView>),
}

/// The whole page for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The action of the bar.
    pub mode: Mode,
    /// The body.
    pub body: Body,
}

/// What the snapshot is built from.
#[derive(Debug, Clone, Copy)]
pub struct Inputs<'a> {
    /// The flow's state.
    pub state: &'a State,
    /// How long the search for the Fallout 3 folder has run.
    pub looking_fallout3: Option<Duration>,
    /// How long the search for the package has run.
    pub searching: Option<Duration>,
    /// The Downloads folder is watched for the file.
    pub watching: bool,
    /// The installer file's path is typed in: no dialog can open.
    pub typed_file: bool,
    /// The file the watch found, waiting for Use or Ignore.
    pub offered: Option<&'a PackageInfo>,
    /// The search for the Fallout 3 folder ended with nothing.
    pub fallout3_missing: bool,
    /// Why the Fallout 3 folder was not found or not saved.
    pub fallout3_failed: Option<&'a str>,
    /// Why the package found was not saved.
    pub save_failed: Option<&'a str>,
    /// Why the sources could not be read again.
    pub refresh_failed: Option<&'a str>,
    /// How long the install has run.
    pub running_for: Option<Duration>,
}

/// How far a search of unknown length is after `elapsed`: it creeps towards the end and never gets there, so the
/// bar moves while the search runs and names the places one after the other.
pub fn search_progress(elapsed: Duration) -> f32 {
    let secs = elapsed.as_secs_f32();
    (1.0 - 1.0 / (1.0 + secs / 2.0)).clamp(0.0, 0.95)
}

/// The stage of the install a phase of its stream is in: unknown phases are in the first.
pub fn stage_of(phase: &str) -> usize {
    PHASES.iter().position(|p| *p == phase).unwrap_or(0)
}

/// The seconds the install still needs from the share done after `secs` seconds; none while there is too little to
/// go on.
pub fn seconds_left(fraction: f32, secs: f32) -> Option<f64> {
    if fraction < 0.02 || secs < 5.0 {
        return None;
    }
    Some(f64::from(secs * (1.0 - fraction) / fraction))
}

/// Bytes as whole gigabytes, rounded up, so a shortage is never understated.
pub fn gb(bytes: u64) -> String {
    // Decimal gigabytes, as the demo and drive tools show them.
    const GB: u64 = 1000 * 1000 * 1000;
    bytes.div_ceil(GB).to_string()
}

/// A size in bytes as megabytes or gigabytes, for the package found.
pub fn size_text(bytes: u64) -> String {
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

/// The note under a finished install about redirected files, and the list for Copy details.
pub fn redirected_note(r: &Report) -> Option<(String, String)> {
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

/// What a notice about an error says: what happened, what is untouched, and what the command said. A package the
/// Component refuses as unsupported keeps its raw line for "Copy details" only: nothing in it is for the player.
fn failure(e: &ErrorText, cause: &str, command: Option<&str>) -> NoticeView {
    let said = crate::pages::shared::without_command_hints(cause);
    let shown = if e.id == UNSUPPORTED_PACKAGE.id || said.is_empty() {
        e.detail.to_owned()
    } else {
        format!("{}\n{said}", e.detail)
    };
    let mut copy = format!("{}\n{}", e.what, e.detail);
    if !cause.is_empty() {
        let _ = write!(copy, "\n{cause}");
    }
    if let Some(command) = command {
        let _ = write!(copy, "\n{command}");
    }
    NoticeView::new(NoticeKind::Err, e.what)
        .details(shown)
        .copy(copy)
}

/// The error the problem names, from the page's own, the shell's and the shared ones.
fn error_of(id: &str) -> ErrorText {
    ERRORS
        .iter()
        .chain(crate::catalogue::SHELL_ERRORS)
        .chain(crate::pages::shared::ERRORS)
        .find(|e| e.id == id)
        .copied()
        .unwrap_or(INSTALL_FAILED)
}

/// Whether Install can be pressed: the sources are there, the room is, and no command runs.
pub fn ready(state: &State) -> bool {
    state.instance.is_some()
        && state.sources.ready().is_some()
        && state.missing().is_empty()
        && state.space_missing().is_none()
        && !state.busy()
}

/// Where the install is, in the words of the row.
fn row(state: &State) -> RowView {
    let name = ROW_NAME;
    let sub = ROW_SUB.replace("{gb}", &gb(state.needed_bytes()));
    let flow = state.wizard.flow.step();
    let install = |dis, busy| ButtonView {
        label: super::INSTALL,
        act: Act::Install,
        dis,
        busy,
    };
    let (status, button) = match flow {
        FlowStep::Applying => ((StatusKind::Run, STATUS_INSTALLING), None),
        FlowStep::Cancelling => ((StatusKind::Run, STATUS_CANCELLING), None),
        FlowStep::Planning => (
            (StatusKind::Run, CHECKING_STATUS),
            Some(install(true, true)),
        ),
        FlowStep::Done if state.outcome() == Some(Outcome::Completed) => {
            ((StatusKind::Ok, STATUS_INSTALLED), None)
        }
        FlowStep::Done => {
            let (label, act) = if state.resumable() {
                (RESUME, Act::Resume)
            } else {
                (TRY_AGAIN, Act::TryAgain)
            };
            (
                (StatusKind::Wait, NOT_INSTALLED),
                Some(ButtonView {
                    label,
                    act,
                    dis: false,
                    busy: false,
                }),
            )
        }
        FlowStep::Input | FlowStep::Review => (
            (StatusKind::Wait, NOT_INSTALLED),
            Some(install(!ready(state), false)),
        ),
    };
    RowView {
        name,
        sub,
        status,
        button,
    }
}

/// The progress bar: while the install runs, and where it ended after it went through.
fn progress(state: &State, running_for: Option<Duration>) -> Option<ProgressView> {
    let flow = state.wizard.flow.step();
    let running = matches!(flow, FlowStep::Applying | FlowStep::Cancelling);
    let installed = state.finished_install();
    if !running && !installed {
        return None;
    }
    let p = state.progress.clone().unwrap_or_default();
    let fraction = Progress::fraction(&p);
    let stages: Vec<&'static str> = PHASES.iter().map(|p| phase_words(p)).collect();
    if installed {
        return Some(ProgressView {
            pct: Some(100.0),
            stage: stages.len() - 1,
            stages,
            done: true,
            right: String::new(),
        });
    }
    let left = fraction.and_then(|f| seconds_left(f, running_for.map_or(0.0, |d| d.as_secs_f32())));
    Some(ProgressView {
        pct: fraction.map(|f| (f * 100.0).round()),
        stage: stage_of(&p.phase),
        stages,
        done: false,
        right: crate::ui::time_bar::eta_text(left),
    })
}

/// The Fallout 3 folder.
fn fallout3(i: &Inputs, path: Option<&str>) -> FolderView {
    let found = path.is_some();
    let state = if i.looking_fallout3.is_some() {
        FolderState::Run
    } else if found {
        FolderState::Ok
    } else {
        FolderState::Err
    };
    let mut notices = Vec::new();
    if i.fallout3_missing {
        notices.push(failure(&FALLOUT3_NOT_FOUND, "", None));
    }
    if let Some(why) = i.fallout3_failed {
        notices.push(failure(&FALLOUT3_NOT_SAVED, why, None));
    }
    FolderView {
        label: FALLOUT3_LABEL,
        path: path.unwrap_or_default().to_owned(),
        state,
        p: i.looking_fallout3.map(search_progress),
        ok: found.then(|| FALLOUT3_FOUND.to_owned()),
        fail: FALLOUT3_FAIL.to_owned(),
        places: super::FALLOUT3_PLACES.to_vec(),
        typed: true,
        notices,
    }
}

/// The TTW installer file, with the notices of its search and its watch.
fn file(i: &Inputs, path: Option<&str>) -> FolderView {
    let found = path.is_some();
    let searching = i.state.found == Found::Searching;
    let state = if searching || (!found && i.watching) {
        FolderState::Run
    } else if found {
        FolderState::Ok
    } else {
        FolderState::Err
    };
    let mut notices = Vec::new();
    if let Some(info) = i.offered {
        let name = info.path.file_name().map_or_else(
            || info.path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        notices.push(
            NoticeView::new(NoticeKind::Ok, super::WATCH_ASK.replace("{file}", &name))
                .inline()
                .action(Press::new(USE, Act::UseOffered, ButtonKind::Primary))
                .action(Press::new(IGNORE, Act::IgnoreOffered, ButtonKind::Ghost)),
        );
    }
    match &i.state.found {
        Found::Found { file, size, .. } if path != Some(file.as_str()) => {
            let detail = if *size > 0 {
                format!("{file} ({})", size_text(*size))
            } else {
                file.clone()
            };
            notices.push(
                NoticeView::new(NoticeKind::Ok, FOUND)
                    .inline()
                    .details(detail)
                    .action(Press::new(USE_THIS, Act::UseFound, ButtonKind::Primary)),
            );
        }
        Found::NotFound { folder } if !found => notices.push(
            NoticeView::new(NoticeKind::Info, NOT_FOUND)
                .inline()
                .details(format!("{LOOKED_IN} {folder}")),
        ),
        _ => {}
    }
    if let Some(why) = i.save_failed {
        notices.push(failure(&PACKAGE_NOT_SAVED, why, None));
    }
    FolderView {
        label: FILE_LABEL,
        path: path.unwrap_or_default().to_owned(),
        state,
        p: searching.then(|| search_progress(i.searching.unwrap_or_default())),
        ok: found.then(|| FILE_FOUND.to_owned()),
        fail: if i.watching {
            FILE_WATCHING.to_owned()
        } else {
            FILE_FAIL.to_owned()
        },
        places: super::FILE_PLACES.to_vec(),
        typed: i.typed_file,
        notices,
    }
}

/// The notices inside the panel, after the row: why the install did not go through, and the room.
fn inside(state: &State) -> Vec<NoticeView> {
    let mut notices = Vec::new();
    if let Some(p) = &state.problem {
        let e = error_of(p.id);
        notices.push(failure(&e, &p.cause, p.command.as_deref()));
    }
    if state.space_missing().is_some() {
        let free = state.space.ready().copied().unwrap_or_default();
        notices.push(
            NoticeView::new(
                NoticeKind::Err,
                SPACE_SHORT_NOTICE
                    .replace("{need}", &gb(state.needed_bytes()))
                    .replace("{free}", &gb(free)),
            )
            .details(SPACE_BODY)
            .action(Press::new(
                CHANGE_STORAGE,
                Act::ChangeStorage,
                ButtonKind::Sec,
            ))
            .more(Press::new(FREE_SPACE, Act::FreeUp, ButtonKind::Sec)),
        );
    } else if matches!(state.space, Fetch::Failed(_)) {
        notices.push(
            NoticeView::new(
                NoticeKind::Warn,
                SPACE_UNKNOWN.replace("{need}", &gb(state.needed_bytes())),
            )
            .inline(),
        );
    }
    notices
}

/// The notices under the panel: the Mod is in, and what the installer did on the way.
fn after(state: &State, refresh_failed: Option<&str>) -> Vec<NoticeView> {
    let mut notices = Vec::new();
    if state.finished_install() {
        notices.push(NoticeView::new(NoticeKind::Ok, DONE_TITLE).details(DONE_BODY));
        if let Some((line, list)) = state.result.as_ref().and_then(redirected_note) {
            notices.push(NoticeView::new(NoticeKind::Warn, line.clone()).copy(
                crate::shell::copy_text(super::REDIRECTED_DOING, &line, &list),
            ));
        }
    }
    if let Some(why) = refresh_failed {
        notices.push(
            NoticeView::new(NoticeKind::Warn, REFRESH_FAILED)
                .inline()
                .details(why.to_owned()),
        );
    }
    notices
}

/// What the page shows, from what it knows.
pub fn snapshot(i: &Inputs) -> Snapshot {
    let state = i.state;
    let mode = match state.wizard.flow.step() {
        FlowStep::Applying => Mode::Running { cancelling: false },
        FlowStep::Cancelling => Mode::Running { cancelling: true },
        _ if state.finished_install() => Mode::Installed,
        _ => Mode::Idle,
    };
    if state.instance.is_none() {
        let notice = NoticeView::new(NoticeKind::Warn, NO_INSTANCE).action(Press::new(
            OPEN_SETTINGS,
            Act::OpenSettings,
            ButtonKind::Sec,
        ));
        return Snapshot {
            mode,
            body: Body::NoInstance(notice),
        };
    }
    let body = match &state.sources {
        Fetch::Idle | Fetch::Loading => {
            Body::Reading(NoticeView::new(NoticeKind::Info, super::READING).spin(true))
        }
        Fetch::Failed(why) => {
            Body::Unreadable(failure(&SOURCES_UNREADABLE, why, None).action(Press::new(
                CHECK_AGAIN,
                Act::RetrySources,
                ButtonKind::Sec,
            )))
        }
        Fetch::Ready(sources) => Body::Install(Box::new(InstallView {
            fallout3: fallout3(i, sources.fallout3.as_deref()),
            file: file(i, sources.package.as_deref()),
            watching: i.watching,
            row: row(state),
            progress: progress(state, i.running_for),
            inside: inside(state),
            after: after(state, i.refresh_failed),
        })),
    };
    Snapshot { mode, body }
}

/// The buttons of the bar for `mode`: the one that is not a plain Close.
pub fn bar_press(mode: Mode) -> Press {
    match mode {
        Mode::Running { .. } => Press::new(CANCEL, Act::Cancel, ButtonKind::Ghost),
        Mode::Installed => Press::new(DONE, Act::Done, ButtonKind::Primary),
        Mode::Idle => Press::new(CLOSE, Act::Close, ButtonKind::Ghost),
    }
}

impl NoticeView {
    /// A text said once, for tests: the sentence and its details together.
    #[cfg(test)]
    pub fn said(&self) -> String {
        format!("{} {}", self.text, self.details.clone().unwrap_or_default())
    }
}
