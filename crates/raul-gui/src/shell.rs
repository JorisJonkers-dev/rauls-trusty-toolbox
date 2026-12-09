// SPDX-License-Identifier: GPL-3.0-only
//! The app shell of `docs/design/mockup.html` (UI-RULES P1, A1, A2, G1 to G6): the top bar with the setup strip
//! and Play, the sidebar of two groups, the page header, the footer status line, routing by number keys, and the
//! dialog layer. Below 860 px the sidebar becomes a wrapping bar under the top bar.
//!
//! It also holds the one error widget every error surface draws through ([`error_widget`]): selectable text and a
//! "Copy details" button whose text [`copy_text`] builds.

use crate::catalogue as msg;
use crate::changes::{Request, Unsaved};
use crate::dialog::{Answer, Dialog, Dialogs, NameField};
use crate::icons::{self, Icon};
use crate::jobs::Jobs;
use crate::overlays::Overlays;
use crate::pages::{self, NavFacts, Page, PageCx, SetupOffer, ShellState, Task, Untested};
use crate::play_state::PlayState;
use crate::store::{AppState, DEFAULT_PROFILE, ProfileData, Store};
use crate::theme::{self, Tokens};
use crate::widgets;
use eframe::egui::{self, Color32, RichText, Stroke};
use raul_ui_model::dialog::Named;
use raul_ui_model::job::{JobId, JobState, JobView};
use raul_ui_model::keymap::Keymap;
use raul_ui_model::pages::profile_versions::{discard_command, save_command, update_command};
use raul_ui_model::pages::{Attention, Flow, Group, PageId, Severity, View};
use raul_ui_model::palette::{
    self, Action as PaletteAction, Do, Entry, Page as PalettePage, Palette,
};
use raul_ui_model::profiles::{
    DUPLICATE_PROFILE_BODY, MenuItem, NEW_PROFILE_BODY, Profile, ProfileAction, Profiles,
};
use raul_ui_model::toast::UndoTarget;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

/// Below this width the sidebar wraps into a bar under the top bar (UI-RULES P1).
pub const NARROW: f32 = 860.0;
/// The sidebar's width (SPEC section 4, `.side`).
const SIDEBAR: f32 = 216.0;
/// The widest the first-run wizard's column gets (`.wiz .inner`).
const WIZARD_WIDTH: f32 = crate::layout::WIZARD_WIDTH;
/// The top bar's row: 56 visible plus the 8 above it (`.top`, margin 8 8 0).
const TOP_ROW: f32 = 64.0;
/// The top bar's visible height.
const TOP_HEIGHT: f32 = 56.0;
/// The footer's height (`.foot`).
const FOOT_HEIGHT: f32 = 32.0;
/// A sidebar item's height (`.nav`).
const NAV_HEIGHT: f32 = 42.0;
/// The content's side padding (`.mscroll`).
const CONTENT_SIDE: f32 = crate::layout::PAGE_MARGIN_X;
/// The content's top padding.
const CONTENT_TOP: f32 = crate::layout::PAGE_MARGIN_TOP;
/// The content's bottom padding, which clears the action bar.
const CONTENT_BOTTOM: f32 = crate::layout::PAGE_END_ROOM;

/// Where a test finds what the page body's scroll area measured in its last frame.
#[cfg(test)]
const PAGE_SCROLL_PROBE: &str = "page-scroll-probe";

/// What the page body's scroll area measured: its content height against the bottom of what the page drew.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
struct PageScroll {
    content_height: f32,
    drawn_bottom: f32,
    content_top: f32,
    viewport_height: f32,
}

const PROFILE_NEW: &str = "profile-new";
const PROFILE_DUPLICATE: &str = "profile-duplicate";
const PROFILE_RENAME: &str = "profile-rename";
const PROFILE_DELETE: &str = "profile-delete";

/// How many frames a palette task the page could not take yet is offered to it before the person is told it did not
/// run: a page that is still reading its data takes it a frame or two later.
const TASK_WAIT_FRAMES: u32 = 30;

crate::texts!(TEXTS {
    TASK_NOT_NOW = "The page could not do that yet. Try again in a moment.";
    CHANGES_NO_INSTANCE = "No Instance is set up yet, so the change was not made.";
    CHANGES_FAILED = "The change did not go through: {why}";
    INSTANCE_UNREAD = "The Instance could not be read: {why}. Trying again in a moment.";
    JOB_MORE = "{n} more";
    JOB_RUNNING = "Running";
    QUIT_TITLE = "Quit Raul’s Toolbox?";
    QUIT_ACTION = "Quit and stop";
    QUIT_THE_GAME = "The game";
    QUIT_STOPPING = "Stopping before it quits";
});

/// The id of the dialog that asks before a quit stops running jobs.
const QUIT_ASK: &str = "quit-running";

/// How long a quit waits for the jobs to end before it closes anyway: the runner's own grace plus a moment. What is
/// still running then ends by itself, each program watching the window ([`raul_runner::exit_with_owner`]).
const QUIT_WAIT: std::time::Duration = std::time::Duration::from_secs(8);

/// Where a quit stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Quit {
    /// No quit was asked.
    #[default]
    Idle,
    /// The dialog asks whether to stop the running jobs and quit.
    Asking,
    /// The jobs were asked to stop since this instant; the window closes when they have ended.
    Stopping(std::time::Instant),
    /// The window may close now.
    Closing,
}

/// What the quit dialog says: what runs and what the quit does to it.
pub fn quit_body(running: &[String]) -> String {
    let what = match running {
        [one] => format!("{one} is running."),
        many => format!("{} jobs are running.", many.len()),
    };
    let them = if running.len() == 1 { "it" } else { "them" };
    format!("{what} Quit and stop {them}? A stopped run is kept as interrupted.")
}

/// The whole window.
pub struct App {
    tokens: Tokens,
    pages: Vec<Box<dyn Page>>,
    view: View,
    shell: ShellState,
    dialogs: Dialogs,
    /// The command palette and the Shortcuts overlay.
    overlays: Overlays,
    jobs: Jobs,
    styled: bool,
    smoke: Option<u32>,
    /// Where a quit stands: asked about, stopping the jobs, or closing.
    quit: Quit,
    instance: InstanceLookup,
    /// The read of the Profile's versions that keeps the changes bar true on every page.
    versions: VersionsWatch,
    /// The profiles; [`App::with_store`] reads them and every change is saved.
    profiles: Profiles,
    /// The data of every profile. The entry of `page_profile` is what the pages held when it was last taken from them.
    per_profile: BTreeMap<String, ProfileData>,
    /// The id of the profile whose data the pages hold (see [`App::follow_profile`]).
    page_profile: String,
    /// The profile just made as a copy and the one it was made from, until the pages move to it.
    copied: Option<(String, String)>,
    /// The Instance and the profile names the Instance was last checked against (see [`App::back_profiles`]).
    backed: Option<(String, Vec<String>)>,
    /// A fixture says the setup is untested; no page owns a record behind it, so the shell keeps it shown.
    untested_pinned: bool,
    store: Option<Store>,
    /// The state of the last frame, which the exit saves again when a write failed.
    latest: Option<AppState>,
    /// The view the last frame showed, to see setup being left.
    last_view: View,
    /// Setup was left on purpose since it was last shown, which the state file keeps.
    setup_left: bool,
    /// A palette task a page could not take yet, with the view it was for and the frames it has waited (see the task
    /// hand-over in [`App::content`]).
    task_wait: Option<(View, u32)>,
    /// The `raul versions` jobs the changes dialog started: one that ends without doing what it was asked says so
    /// and brings the dialog back.
    changes: Vec<PendingChange>,
}

/// A change the dialog asked for whose command runs.
#[derive(Debug)]
struct PendingChange {
    job: JobId,
    request: Request,
    /// The dialog as the change was asked from it, which comes back when the command fails.
    from: Unsaved,
    /// The Profile that was active then: the dialog comes back for no other.
    profile: String,
}

/// Opens the dialog where `request` was asked from, with what the person typed.
fn reopen(unsaved: &mut Unsaved, request: &Request) {
    match request {
        Request::Create(name) => unsaved.open_name(name),
        Request::Discard | Request::SaveCurrent => unsaved.open_list(),
    }
}

/// [`reopen`] for several requests at once: one with a typed name wins, so the name is not lost.
fn reopen_for(unsaved: &mut Unsaved, requests: &[&Request]) {
    let typed = requests.iter().find(|r| matches!(r, Request::Create(_)));
    if let Some(request) = typed.or_else(|| requests.first()) {
        reopen(unsaved, request);
    }
}

/// How the shell keeps [`ShellState::instance`] current: one `raul config get instance` at start, and another after
/// each `raul config set` or `unset` job ends. A lookup that fails says why once and is tried again after a wait that
/// doubles with each failure, so one bad answer does not leave every page without an Instance for the session.
#[derive(Debug, Default)]
struct InstanceLookup {
    /// Whether the first lookup was started.
    asked: bool,
    /// The Instance is given, as in a fixture: nothing looks it up.
    fixed: bool,
    /// The lookup that runs.
    job: Option<JobId>,
    /// Configuration changes already seen to end.
    seen: HashSet<JobId>,
    /// A configuration change ended while a lookup ran: look again once it ends, or the last one failed.
    again: bool,
    /// How many looks failed in a row; the wait before the next one grows with each.
    failures: u32,
    /// The time the next look may start, in the frame clock of [`ShellState::now`].
    at: f64,
}

impl InstanceLookup {
    /// Plans another look: `now` plus a wait of 2 seconds that doubles with each failure in a row, up to a minute.
    fn retry(&mut self, now: f64) {
        self.failures = self.failures.saturating_add(1);
        let doubling = i32::try_from(self.failures).unwrap_or(5).min(5);
        self.at = now + 2.0_f64.powi(doubling);
        self.again = true;
    }
}

/// Reads the Profile's versions (`raul versions list`) when the window starts and again after every job that wrote
/// something, so the changes bar ("You have unsaved changes") shows on every page as soon as the Profile differs from
/// its current version, and a Profile with no version yet is offered one. Before, only the Versions page read it.
#[derive(Debug, Default)]
struct VersionsWatch {
    /// The versions are given, as in a fixture: nothing reads them again behind the shell state the fixture shows.
    fixed: bool,
    /// The read that runs.
    job: Option<JobId>,
    /// Writing jobs already seen to end.
    seen: HashSet<JobId>,
    /// The Instance the last read was for; a new Instance reads again.
    instance: Option<String>,
    /// A write ended while a read ran: read again once it ends.
    again: bool,
}

impl std::fmt::Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("view", &self.view)
            .finish_non_exhaustive()
    }
}

/// The engine build every fixture shows in the top bar unless it sets its own.
const FIXTURE_ENGINE: &str = "0.24.0";

impl App {
    /// The shell on Home with every registered page, running its jobs through `jobs`.
    pub fn new(jobs: Jobs) -> App {
        App {
            tokens: theme::DARK,
            pages: pages::registry(),
            view: View::Page(PageId::Home),
            shell: ShellState::default(),
            dialogs: Dialogs::default(),
            overlays: Overlays::default(),
            jobs,
            styled: false,
            smoke: None,
            quit: Quit::Idle,
            instance: InstanceLookup::default(),
            versions: VersionsWatch::default(),
            profiles: default_profiles(),
            per_profile: BTreeMap::new(),
            page_profile: DEFAULT_PROFILE.to_owned(),
            copied: None,
            backed: None,
            untested_pinned: false,
            store: None,
            latest: None,
            last_view: View::Page(PageId::Home),
            setup_left: false,
            task_wait: None,
            changes: Vec::new(),
        }
    }

    /// The shell with what the state file holds: the display and the section folds go into `ctx` (which is set up
    /// with that display), the pages get their data, and every later change is saved. A missing or damaged file
    /// gives the defaults.
    #[must_use]
    pub fn with_store(mut self, mut store: Store, ctx: &egui::Context) -> App {
        let state = store.load();
        crate::set_up_with(ctx, state.shared.appearance);
        pages::settings::set_folds(ctx, state.shared.folds.clone());
        for page in &mut self.pages {
            page.restore(&state);
        }
        state.active_profile().clone_into(&mut self.page_profile);
        self.per_profile = state.per_profile;
        if let Some(profiles) = state.shared.profiles {
            self.profiles = profiles;
        }
        // Setup that was started and neither finished nor left on purpose opens again, where it stopped.
        if state.shared.setup.unfinished() {
            self.shell.setup = SetupOffer::Resume;
        }
        self.store = Some(store);
        self
    }

    /// The state the window keeps between runs, as it is now.
    fn state(&self, ctx: &egui::Context) -> AppState {
        let mut state = AppState {
            per_profile: self.per_profile.clone(),
            page_profile: Some(self.page_profile.clone()),
            ..AppState::default()
        };
        state.shared.appearance = theme::display(ctx);
        state.shared.folds = pages::settings::folds(ctx);
        for page in &self.pages {
            page.capture(&mut state);
        }
        state.shared.setup.left |= self.setup_left;
        state.shared.profiles = Some(self.profiles.clone());
        state.page_profile = None;
        // A deleted profile takes its data along, so a later profile with its id starts empty.
        state
            .per_profile
            .retain(|id, _| self.profiles.get(id).is_some());
        state
    }

    /// Moves the pages to the data of the active profile when that changed: takes the data of the one they hold, then
    /// gives them the data of the new one. A copy starts with the known stable setups of the profile it was made from.
    /// While a run goes on, the pages keep the profile it started in, so its result is saved there.
    fn follow_profile(&mut self, ctx: &egui::Context) {
        if self.profiles.active().id == self.page_profile
            || !self.shell.stability_passes.is_empty()
            || !self.shell.stability_forgets.is_empty()
            || self.pages.iter().any(|p| p.holds_profile())
        {
            return;
        }
        let mut state = self.state(ctx);
        let active = self.profiles.active().clone();
        if let Some((id, from)) = self.copied.take()
            && id == active.id
            && let Some(source) = state.per_profile.get(&from)
        {
            let stability = source.stability.clone();
            state.per_profile.entry(id).or_default().stability = stability;
        }
        for page in &mut self.pages {
            page.restore(&state);
        }
        self.per_profile = state.per_profile;
        self.page_profile = active.id;
        ctx.request_repaint();
    }

    /// Saves the state when it changed since it was read or last saved.
    fn persist(&mut self, ctx: &egui::Context) {
        if self.store.is_some() {
            let state = self.state(ctx);
            if let Some(store) = &mut self.store {
                store.save(&state);
            }
            self.latest = Some(state);
        }
    }

    /// The shell showing only `page` with `shell` around it, as the tests show a fixture.
    ///
    /// # Panics
    /// When the fixture's view is not in the page registry, so a fixture never renders as a blank page.
    pub fn fixture(fixture: pages::Fixture, jobs: Jobs) -> App {
        let view = fixture.page.view();
        let mut app = App::new(jobs);
        let slot = app
            .pages
            .iter_mut()
            .find(|p| p.view() == view)
            .expect("a fixture's view is in the page registry");
        *slot = fixture.page;
        app.view = view;
        app.shell = fixture.shell;
        // A fixture can name the active profile and say the setup is untested; the shell keeps both as given.
        if !app.shell.active_profile.is_empty() {
            let name = app.shell.active_profile.clone();
            app.profiles = Profiles::new(
                vec![Profile {
                    id: name.to_lowercase(),
                    name,
                    copied_from: None,
                }],
                app.shell.active_profile.to_lowercase(),
            );
        }
        // The fixture's page already shows the data of its profile.
        app.profiles.active().id.clone_into(&mut app.page_profile);
        app.untested_pinned = app.shell.untested == Untested::Shown;
        // The top bar shows the engine build as the design demo does, whatever a page's fixture gives.
        app.shell
            .engine_version
            .get_or_insert_with(|| FIXTURE_ENGINE.to_owned());
        // A fixture's shell state is given; nothing looks the Instance or the versions up behind it.
        app.instance.fixed = true;
        app.versions.fixed = true;
        app
    }

    /// Starts `command` with `rest` as a page would; for tests.
    ///
    /// # Errors
    /// As [`Jobs::start`].
    pub fn start_job(
        &mut self,
        command: &raul_ui_service::registry::Command,
        rest: Vec<String>,
    ) -> Result<JobId, raul_ui_model::job::JobError> {
        self.jobs
            .start(command.action, command.args(rest), command.writes)
    }

    /// The jobs of the window, so a test starts the one it needs (a benchmark that holds the game).
    pub fn jobs_mut(&mut self) -> &mut Jobs {
        &mut self.jobs
    }

    /// Waits until every job started so far has ended, as tests do before they look.
    pub fn wait_for_jobs(&mut self, timeout: std::time::Duration) -> bool {
        self.jobs.wait_all(timeout)
    }

    /// Closes the window after `frames` frames: the headless smoke test of the release build.
    #[must_use]
    pub fn closing_after(mut self, frames: u32) -> App {
        self.smoke = Some(frames);
        self
    }

    /// What is shown.
    pub fn view(&self) -> View {
        self.view
    }

    /// Opens `view`.
    pub fn open(&mut self, view: View) {
        self.view = view;
    }

    /// The dialog layer.
    pub fn dialogs(&self) -> &Dialogs {
        &self.dialogs
    }

    /// The profiles of this session; [`App::with_store`] reads them and every change is saved.
    pub fn profiles(&self) -> &Profiles {
        &self.profiles
    }

    /// The profiles of this session, for a caller that adds some.
    pub fn profiles_mut(&mut self) -> &mut Profiles {
        &mut self.profiles
    }

    /// The shared shell state.
    pub fn shell_mut(&mut self) -> &mut ShellState {
        &mut self.shell
    }

    /// Draws one frame.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.styled {
            self.jobs.repaint_with(&ctx);
            self.styled = true;
        }
        if !crate::is_set_up(&ctx) {
            // Fonts and styles apply from the next frame; draw from then on.
            crate::set_up(&ctx);
            ctx.request_repaint();
            return;
        }
        self.shell.now = ctx.input(|i| i.time);
        self.quit_flow(&ctx);
        self.shell.picker.begin_frame();
        self.overlay_keys(&ctx);
        self.jobs.poll();
        self.jobs.watch_instance(self.shell.instance.as_deref());
        self.pages_in_background(&ctx);
        self.track_instance();
        self.track_versions();
        let narrow = ctx.content_rect().width() < NARROW;
        let t = self.tokens;
        let page_bg = egui::Frame::new().fill(t.bg.color());
        egui::Panel::top("top")
            .frame(page_bg.inner_margin(egui::Margin {
                left: 8,
                right: 8,
                top: 8,
                bottom: 0,
            }))
            .exact_size(TOP_ROW)
            .resizable(false)
            .show_separator_line(false)
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("foot")
            .frame(page_bg.inner_margin(egui::Margin::symmetric(16, 0)))
            .exact_size(FOOT_HEIGHT)
            .resizable(false)
            .show_separator_line(false)
            .show(ui, |ui| self.footer(ui));
        // The wizard fills the window with no sidebar (docs/design/screenshots 01 to 17).
        let wizard = self.view == View::Flow(Flow::Setup);
        if wizard {
            // No navigation while setup is shown.
        } else if narrow {
            egui::Panel::top("nav")
                .frame(page_bg.inner_margin(egui::Margin::symmetric(8, 6)))
                .show_separator_line(false)
                .show(ui, |ui| self.nav(ui, true));
        } else {
            egui::Panel::left("side")
                .frame(page_bg.inner_margin(egui::Margin::symmetric(8, 12)))
                .resizable(false)
                .exact_size(SIDEBAR)
                .show_separator_line(false)
                .show(ui, |ui| self.nav(ui, false));
        }
        egui::CentralPanel::default_margins()
            .frame(page_bg.inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| self.content(ui));
        self.dialogs.show(&ctx, &t);
        // Before the dialog is drawn, so one that a failed change brings back shows in this frame.
        self.track_changes();
        crate::changes::dialog(&ctx, &t, self.shell.unsaved.as_mut());
        self.run_changes_requests();
        self.overlays.shortcuts(&ctx, &t);
        if let Some(pick) = self.overlays.palette(&ctx, &t) {
            self.run_pick(pick);
        }
        self.answers();
        self.toast_layer(&ctx);
        self.route_stability(&ctx);
        // After the frame's UI, so a dialog or a text field it opened already holds the keys.
        self.keys(&ctx);
        self.follow_profile(&ctx);
        self.back_profiles();
        self.persist(&ctx);
        self.shell.picker.end_frame();
        self.track_setup();
        if let Some(view) = self.shell.go_to.take() {
            self.view = view;
        }
        if let Some(left) = &mut self.smoke {
            if *left == 0 {
                crate::SMOKE_FRAMES_DRAWN.store(true, std::sync::atomic::Ordering::SeqCst);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                *left -= 1;
                ctx.request_repaint();
            }
        }
    }

    /// Hands the stability tests that passed to the page that owns the Known stable record, and shows that record to the
    /// pages that read it. Before the save, so a pass is on disk the frame it was recorded.
    fn route_stability(&mut self, ctx: &egui::Context) {
        let passes = std::mem::take(&mut self.shell.stability_passes);
        if !passes.is_empty() {
            for page in &mut self.pages {
                page.record_passes(&passes);
            }
            ctx.request_repaint();
        }
        let forgets = std::mem::take(&mut self.shell.stability_forgets);
        if !forgets.is_empty() {
            for page in &mut self.pages {
                page.forget_passes(&forgets);
            }
            ctx.request_repaint();
        }
        if self.shell.untested == Untested::Dismissed {
            for page in &mut self.pages {
                page.dismiss_untested();
            }
            ctx.request_repaint();
        }
        self.shell.stability = self.pages.iter().find_map(|p| p.stability()).cloned();
        if self.shell.untested == Untested::Dismissed {
            self.untested_pinned = false;
        }
        let running = self.shell.stability_running.is_some();
        let untested = self.untested_pinned || self.pages.iter().any(|p| p.untested_setup());
        // While a test runs every page says it is being tested, whatever the page's own read is doing: a page that
        // reads again as it is drawn has not read its setup yet, and the banner must not blink off under the run.
        self.shell.untested = if running || untested {
            Untested::Shown
        } else {
            Untested::Hidden
        };
    }

    /// Notices setup being left or shown: leaving it by any way but Go to Home is leaving on purpose, and the state file
    /// keeps that until setup is shown again.
    fn track_setup(&mut self) {
        let setup = View::Flow(Flow::Setup);
        if self.view == setup {
            self.setup_left = false;
        } else if self.last_view == setup {
            self.setup_left = true;
        }
        self.last_view = self.view;
    }

    /// Lets every page do its work that must not wait for the page to be open (see [`Page::background`]).
    fn pages_in_background(&mut self, ctx: &egui::Context) {
        let tokens = self.tokens;
        for page in &mut self.pages {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut self.shell,
                dialogs: &mut self.dialogs,
                jobs: &mut self.jobs,
                repaint: Some(ctx.clone()),
            };
            page.background(&mut cx);
        }
    }

    /// Keeps [`ShellState::instance`] current (see [`InstanceLookup`]).
    fn track_instance(&mut self) {
        // While setup runs the pages do not read the Instance: the wizard names its profile, and a read started now
        // would name the profile the wizard renames a moment later. The lookup starts again once setup is left.
        let in_setup = self.view == View::Flow(Flow::Setup);
        let now = self.shell.now;
        let lookup = &mut self.instance;
        if lookup.fixed {
            return;
        }
        if in_setup {
            lookup.again |= lookup.asked;
            return;
        }
        if let Some(id) = lookup.job
            && self.jobs.is_over(id)
        {
            lookup.job = None;
            let answer = self
                .jobs
                .output(id)
                .filter(|o| o.code == Some(0))
                .and_then(|o| instance_of(&o.stdout));
            if let Some(found) = answer {
                self.shell.instance = found;
                lookup.failures = 0;
                lookup.at = 0.0;
            } else {
                // A lookup that did not answer says why once, then looks again after a growing wait: without one,
                // a single bad `raul config get` left every page without an Instance for the whole session. A command
                // that ended well but named nothing readable gave no reason to say, so it only looks again.
                let failed = self.jobs.output(id).is_none_or(|o| o.code != Some(0));
                if failed && lookup.failures == 0 {
                    let why = self.jobs.output(id).map_or_else(
                        || {
                            self.jobs
                                .failure(id)
                                .map_or_else(String::new, |f| f.what.clone())
                        },
                        crate::pages::settings::failure_of,
                    );
                    self.shell
                        .toast(INSTANCE_UNREAD.replace("{why}", without_command(&why)));
                }
                lookup.retry(now);
            }
        }
        let changed = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| {
                j.op == raul_ui_service::registry::Action::Config.command()
                    && j.writes
                    && matches!(j.state, JobState::Finished(_))
            })
            .filter(|j| lookup.seen.insert(j.id))
            .count()
            > 0;
        if changed {
            lookup.again = true;
        }
        let first = !lookup.asked;
        if lookup.job.is_none() && (first || (lookup.again && now >= lookup.at)) {
            let Some(cmd) = raul_ui_service::registry::command("config-get") else {
                lookup.retry(now);
                return;
            };
            match self
                .jobs
                .start(cmd.action, cmd.args(["instance".to_owned()]), cmd.writes)
            {
                Ok(id) => {
                    lookup.asked = true;
                    lookup.again = false;
                    lookup.job = Some(id);
                }
                // Nothing could be started: look again later rather than spend every frame on it.
                Err(_) => lookup.retry(now),
            }
        }
    }

    /// Keeps the changes bar true: see [`VersionsWatch`]. An open changes dialog is never replaced under the person,
    /// and a fixture's shell state is left as it was given.
    fn track_versions(&mut self) {
        if self.versions.fixed {
            return;
        }
        if self.view == View::Flow(Flow::Setup) {
            return;
        }
        let Some(instance) = self.shell.instance.clone() else {
            return;
        };
        let watch = &mut self.versions;
        if let Some(id) = watch.job
            && self.jobs.is_over(id)
        {
            watch.job = None;
            let listed = self
                .jobs
                .output(id)
                .filter(|o| o.code == Some(0))
                .and_then(|o| raul_ui_model::pages::profile_versions::parse_list(&o.stdout).ok());
            if let Some(listed) = listed
                && !self
                    .shell
                    .unsaved
                    .as_ref()
                    .is_some_and(crate::changes::Unsaved::dialog_open)
            {
                self.shell.unsaved = Unsaved::keep_dismissal(
                    crate::pages::profile_versions::bar_of(&listed),
                    self.shell.unsaved.as_ref(),
                );
            }
        }
        let wrote = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| j.writes && matches!(j.state, JobState::Finished(_)))
            .filter(|j| watch.seen.insert(j.id))
            .count()
            > 0;
        if wrote || watch.instance.as_deref() != Some(instance.as_str()) {
            watch.again = true;
        }
        if watch.job.is_none() && watch.again {
            watch.again = false;
            watch.instance = Some(instance.clone());
            watch.job = crate::pages::settings::start_job(
                &mut self.jobs,
                &self.shell.active_profile,
                &raul_ui_model::pages::profile_versions::list_command(&instance),
                None,
            )
            .ok();
        }
    }

    /// Ctrl K (Cmd K on macOS) opens the palette, or closes it again, wherever the keyboard is; "?" opens the
    /// Shortcuts overlay unless a text field or an overlay has the keyboard. A dialog holds both back.
    fn overlay_keys(&mut self, ctx: &egui::Context) {
        if self.dialogs.is_open() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            if self.overlays.palette_open() {
                self.overlays.close_palette();
            } else {
                self.open_palette();
            }
            return;
        }
        let question = ctx.input(|i| {
            i.key_pressed(egui::Key::Questionmark)
                || i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Text(t) if t == "?"))
        });
        if question && !self.overlays.is_open() && !ctx.egui_wants_keyboard_input() {
            self.overlays.open_shortcuts();
        }
    }

    /// The palette's rows (F-OVERLAY-08): the pages and actions this window can open or run, "Switch to" each
    /// profile, and every mod. A page the window has no screen for (Real data) is left out.
    fn palette_entries(&self) -> Vec<Entry> {
        let mut all: Vec<Entry> = palette::entries(&Keymap::default(), false)
            .into_iter()
            .filter(|e| match &e.action {
                Do::Page(p) => page_view(*p).is_some(),
                _ => true,
            })
            .collect();
        let profiles: Vec<(String, String)> = self
            .profiles
            .list()
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        all.extend(palette::profile_entries(&profiles));
        let mods: Vec<_> = self.pages.iter().flat_map(|p| p.palette_mods()).collect();
        all.extend(palette::mod_entries(&mods));
        // About is not in the status bar any more; the palette keeps it reachable.
        all.push(palette::about_entry());
        all
    }

    /// Opens the palette with an empty query.
    fn open_palette(&mut self) {
        let all = self.palette_entries();
        self.overlays.open_palette(Palette::new(all));
    }

    /// Runs the row the person picked, through the same handlers the buttons use.
    fn run_pick(&mut self, pick: Do) {
        let open = |app: &mut App, page: PageId, task: Option<Task>| {
            app.view = View::Page(page);
            app.shell.task = task;
        };
        match pick {
            Do::Page(p) => {
                if let Some(view) = page_view(p) {
                    self.view = view;
                }
            }
            // A switch shows no toast: the demo has none for it.
            Do::Profile(id) => {
                self.profiles.switch(&id);
            }
            Do::About => self.dialogs.open(about()),
            Do::OpenMod(name) => open(self, PageId::Mods, Some(Task::OpenMod(name))),
            Do::Action(action) => match action {
                PaletteAction::Play => self.play(self.play_block()),
                PaletteAction::InstallMod => open(self, PageId::Mods, Some(Task::InstallMod)),
                PaletteAction::SortLoadOrder => {
                    open(self, PageId::LoadOrder, Some(Task::SortLoadOrder));
                }
                PaletteAction::BuildLod => open(self, PageId::Lod, Some(Task::BuildLod)),
                PaletteAction::CheckForUpdates => {
                    open(self, PageId::Versions, Some(Task::CheckForUpdates));
                }
                PaletteAction::NewProfile => self.open_new_profile(),
                PaletteAction::RunStabilityTest => {
                    open(self, PageId::Stability, Some(Task::RunStabilityTest));
                }
                PaletteAction::RunBenchmark => {
                    open(self, PageId::Benchmarks, Some(Task::RunBenchmark));
                }
            },
        }
    }

    /// The New profile dialog.
    fn open_new_profile(&mut self) {
        self.dialogs.open(self.name_dialog(
            PROFILE_NEW,
            "New profile",
            NEW_PROFILE_BODY,
            "Create",
            String::new(),
            None,
        ));
    }

    /// Starts the `raul versions` commands the changes dialog asked for. The Instance is checked before the dialog's
    /// requests are taken: with none there is nothing to run them against, so that is said and the dialog stays. Every
    /// command that starts is kept in [`App::changes`], also when another is refused. Every command that could not
    /// start is said and the dialog reopens for another try, with a typed name kept; one that ran and failed does so
    /// from its job (see [`App::track_changes`]).
    fn run_changes_requests(&mut self) {
        let asked = self
            .shell
            .unsaved
            .as_ref()
            .is_some_and(Unsaved::has_requests);
        if !asked {
            return;
        }
        let Some(instance) = self.shell.instance.clone() else {
            if let Some(unsaved) = self.shell.unsaved.as_mut() {
                // Nothing waits for a change that cannot run: the dialog comes back where it was asked from.
                let requests = unsaved.take_requests();
                reopen_for(unsaved, &requests.iter().collect::<Vec<_>>());
            }
            self.shell.toast(CHANGES_NO_INSTANCE);
            return;
        };
        let Some(unsaved) = self.shell.unsaved.as_mut() else {
            return;
        };
        let requests = unsaved.take_requests();
        let from = unsaved.clone();
        let before = self.changes.len();
        let mut refused = Vec::new();
        for request in requests {
            let command = match &request {
                Request::Discard => discard_command(&instance),
                Request::SaveCurrent => update_command(&instance),
                Request::Create(name) => save_command(&instance, name),
            };
            match crate::pages::settings::start_job(
                &mut self.jobs,
                &self.shell.active_profile,
                &command,
                None,
            ) {
                Ok(job) => self.changes.push(PendingChange {
                    job,
                    request,
                    from: from.clone(),
                    profile: self.shell.active_profile.clone(),
                }),
                Err(said) => refused.push((request, said)),
            }
        }
        if self.changes.len() > before {
            self.shell.versions_due = true;
        }
        if refused.is_empty() {
            self.shell.unsaved = None;
        } else {
            // The dialog comes back, so the person can try again once the other change has ended.
            let again: Vec<&Request> = refused.iter().map(|(request, _)| request).collect();
            reopen_for(unsaved, &again);
            for (_, said) in &refused {
                self.shell.toast(said.what.to_owned());
            }
        }
    }

    /// Says why a change the changes dialog asked for did not go through, which only its job knows, and brings the
    /// dialog back with what the person typed. A dialog that is open already is left as it is, and so is the one of
    /// another Profile.
    fn track_changes(&mut self) {
        let mut failed = Vec::new();
        for change in std::mem::take(&mut self.changes) {
            let why = if let Some(out) = self.jobs.output(change.job) {
                if out.code == Some(0) {
                    continue;
                }
                crate::pages::settings::failure_of(out)
            } else if let Some(why) = self.jobs.failure(change.job) {
                why.what.clone()
            } else {
                self.changes.push(change);
                continue;
            };
            failed.push((change, why));
        }
        for (change, why) in failed {
            self.shell
                .toast(CHANGES_FAILED.replace("{why}", without_command(&why)));
            let open = self
                .shell
                .unsaved
                .as_ref()
                .is_some_and(Unsaved::dialog_open);
            if !open && change.profile == self.shell.active_profile {
                // What was read since the change was asked is newer than what it was asked from, so it is kept.
                let unsaved = self.shell.unsaved.get_or_insert(change.from);
                reopen(unsaved, &change.request);
            }
        }
    }

    /// The number key of each page in `PageId::ALL` order: 1 to 9, then 0 for the tenth page.
    const DIGITS: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

    /// Number keys open the pages, unless a text field or a dialog has the keyboard (UI-RULES P1, K1).
    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.dialogs.is_open() || self.overlays.is_open() {
            return;
        }
        // One key per page, in the sidebar order that `PageId::ALL` gives (see `PageId::key`): 1 to 9 for the first
        // nine pages and 0 for the tenth; a page past the tenth has none.
        let keys = [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
            egui::Key::Num8,
            egui::Key::Num9,
            egui::Key::Num0,
        ];
        let pressed = ctx.input(|i| {
            keys.iter()
                .position(|k| i.key_pressed(*k) && i.modifiers.is_none())
        });
        if let Some(index) = pressed
            && let Some(page) = PageId::from_key(Self::DIGITS[index])
        {
            self.view = View::Page(page);
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let t = self.tokens;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), TOP_HEIGHT),
            egui::Sense::hover(),
        );
        ui.painter().rect_filled(rect, 14.0, t.raise.color());
        let inner = egui::Rect::from_min_max(
            rect.min + egui::vec2(16.0, 0.0),
            rect.max - egui::vec2(10.0, 0.0),
        );
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let ui = &mut bar;
        ui.spacing_mut().item_spacing.x = 6.0;
        let logo = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                brand_mark(ui, &t);
                ui.label(
                    RichText::new(msg::BRAND)
                        .color(t.brand.color())
                        .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                );
            })
            .response;
        // During setup the logo is the way out for a mouse or the keyboard: a button that opens Home.
        if self.view == View::Flow(Flow::Setup) {
            let button = ui
                .interact(
                    logo.rect,
                    ui.make_persistent_id("leave-setup"),
                    egui::Sense::click(),
                )
                .on_hover_text(msg::LEAVE_SETUP_HOVER)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            button.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, msg::LEAVE_SETUP)
            });
            if button.has_focus() {
                ui.painter().rect_stroke(
                    logo.rect.expand(3.0),
                    8.0,
                    Stroke::new(2.0, t.accent.color()),
                    egui::StrokeKind::Outside,
                );
            }
            if button.clicked() {
                // Home must not send the player back into setup; what setup started keeps running.
                self.shell.setup = SetupOffer::Left;
                self.view = View::Page(PageId::Home);
            }
        }
        ui.add_space(10.0);
        // During setup the bar is the logo and the step only: no game, engine, profile, search or Play (demo 01 to 17).
        if self.view == View::Flow(Flow::Setup) {
            let step = self
                .pages
                .iter()
                .find(|p| p.view() == self.view)
                .map_or_else(String::new, |p| p.top_line());
            // Welcome has no step line: the bar says only Setup.
            let line = if step.is_empty() {
                msg::FLOW_SETUP.to_owned()
            } else {
                format!("{} · {step}", msg::FLOW_SETUP)
            };
            ui.label(RichText::new(line).color(t.muted.color()));
            return;
        }
        // Narrow windows drop the chips and then the search pill, so nothing reaches past the right edge.
        let width = inner.width();
        if width >= 700.0 {
            let nv = self.shell.new_vegas.clone();
            if setup_entry(ui, &t, msg::NEW_VEGAS, nv.as_deref()).clicked() {
                self.view = View::Page(PageId::Settings);
            }
            let engine = self.shell.engine_version.clone();
            if top_chip(ui, &t, Icon::Bolt, msg::ENGINE, engine.as_deref(), None).clicked() {
                self.view = View::Page(PageId::Versions);
            }
        }
        if width >= 780.0 {
            let name = self.profiles.active().name.clone();
            let chip = widgets::profile_chip(ui, msg::PROFILE, &name, false);
            self.profile_menu(&chip);
        }
        self.play_and_search(ui, width);
    }

    /// The right end of the top bar: Play, or Stop while the game runs, and the search pill when the bar is `width`
    /// enough for it.
    fn play_and_search(&mut self, ui: &mut egui::Ui, width: f32) {
        let t = self.tokens;
        let mut open_search = false;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let blocked = self.play_block();
            let facts = crate::play_state::PlayFacts {
                playing: self.shell.playing_since.is_some(),
                starting: self.shell.starting_game,
                job: crate::play_state::game_job(self.jobs.table()),
                blocked,
            };
            match crate::play_state::play_state(&facts) {
                PlayState::Playing => {
                    // The demo's Stop with the minutes played, from the time Home started the game.
                    let since = self
                        .shell
                        .playing_since
                        .map_or(0, |s| s.elapsed().as_secs());
                    let label = format!(
                        "{} · {}",
                        msg::STOP,
                        raul_core::playtime::duration_text(since)
                    );
                    if widgets::button_icon(
                        ui,
                        widgets::ButtonKind::Ghost,
                        Some(Icon::Stop),
                        &label,
                    )
                    .clicked()
                    {
                        self.shell.stop_requested = true;
                    }
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_secs(1));
                }
                PlayState::Held(job) => {
                    // A job holds the game: Play would do nothing, so the bar shows the job and the way to it.
                    let label = format!("{} ({})", job.label(), msg::GO_TO);
                    let held = widgets::button_icon(
                        ui,
                        widgets::ButtonKind::Ghost,
                        Some(Icon::Stop),
                        &label,
                    )
                    .on_hover_text(msg::PLAY_HELD_HOVER);
                    if held.clicked() {
                        self.view = View::Page(job.page());
                    }
                }
                PlayState::Starting => {
                    // `raul run` is on its way: Play would do nothing, so it says it is starting and cannot be
                    // pressed (UI-RULES G3: a press is never a silent no-op).
                    let playing = ui.add_enabled_ui(false, |ui| {
                        widgets::button_icon(
                            ui,
                            widgets::ButtonKind::Primary,
                            Some(Icon::Play),
                            crate::pages::home::PLAY_STARTING,
                        )
                    });
                    playing
                        .response
                        .on_disabled_hover_text(crate::pages::home::LINE_STARTING);
                }
                PlayState::Blocked(why) => {
                    // The game cannot start: Play is off and says why, so it never offers a press that does nothing.
                    let off = ui.add_enabled_ui(false, |ui| {
                        widgets::button_icon(
                            ui,
                            widgets::ButtonKind::Primary,
                            Some(Icon::Play),
                            msg::PLAY,
                        )
                    });
                    off.response
                        .on_disabled_hover_text(format!("{} {}", why.what, why.detail));
                }
                PlayState::Ready => {
                    let play = widgets::button_icon(
                        ui,
                        widgets::ButtonKind::Primary,
                        Some(Icon::Play),
                        msg::PLAY,
                    );
                    if play.clicked() {
                        self.play(None);
                    }
                }
            }
            if width >= 1000.0 && search_pill(ui, &t).clicked() {
                open_search = true;
            }
        });
        if open_search {
            self.open_palette();
        }
    }

    /// Whether the changes dialog is open.
    #[cfg(test)]
    pub fn shell_unsaved_dialog_open(&self) -> bool {
        self.shell
            .unsaved
            .as_ref()
            .is_some_and(Unsaved::dialog_open)
    }

    /// How many changes the Profile holds that are not saved.
    #[cfg(test)]
    pub fn unsaved_changes(&self) -> usize {
        self.facts().unsaved_changes
    }

    /// What the pages know for the sidebar badges and header pills, merged: the first page that has read a fact wins, and
    /// the page on show is first, so the pill of its header is what it shows and not what another page last read.
    fn facts(&self) -> NavFacts {
        let view = self.view;
        let (shown, others): (Vec<_>, Vec<_>) = self.pages.iter().partition(|p| p.view() == view);
        let unsaved_changes = self.shell.unsaved.as_ref().map_or(0, Unsaved::pending);
        shown.into_iter().chain(others).map(|p| p.nav_facts()).fold(
            NavFacts {
                unsaved_changes,
                ..NavFacts::default()
            },
            |all, f| NavFacts {
                unsaved_changes: all.unsaved_changes,
                order_errors: all.order_errors.or(f.order_errors),
                update_available: all.update_available || f.update_available,
                enabled_mods: all.enabled_mods.or(f.enabled_mods),
                known_stable: all.known_stable.or(f.known_stable),
            },
        )
    }

    /// The profile menu under `anchor` (a profile chip): the profiles with the active one checked, then New,
    /// Duplicate, Rename and Delete.
    /// Switching calls [`Profiles::switch`] with no toast; the other four open their dialog.
    fn profile_menu(&mut self, anchor: &egui::Response) {
        let t = self.tokens;
        let busy = self
            .jobs
            .table()
            .jobs()
            .iter()
            .any(|j| matches!(j.state, JobState::Running));
        let items = self.menu_items(busy);
        let mut chosen = None;
        egui::Popup::menu(anchor)
            .align(egui::RectAlign::BOTTOM_START)
            .width(250.0)
            .gap(6.0)
            .frame(
                // `.menu`: `raise2` with a deep shadow and a faint edge.
                egui::Frame::new()
                    .fill(t.raise2.color())
                    .stroke(Stroke::new(
                        1.0,
                        if theme::display(&anchor.ctx).high_contrast {
                            t.line.color()
                        } else {
                            // The menu is `raise2`, like the rows of a card behind it: a faint edge keeps it apart.
                            Color32::from_white_alpha(18)
                        },
                    ))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::same(6))
                    .shadow(egui::Shadow {
                        offset: [0, 14],
                        blur: 40,
                        spread: 0,
                        color: Color32::from_black_alpha(153),
                    }),
            )
            .show(|ui| {
                ui.set_width(238.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                menu_head(ui, &t, msg::PROFILES);
                let mut after_profiles = false;
                for item in &items {
                    if !after_profiles && !matches!(item.action, ProfileAction::Switch(_)) {
                        after_profiles = true;
                        // `.sepm`: a hairline with 6 above and below and 8 in from each side.
                        ui.add_space(6.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 1.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            rect.shrink2(egui::vec2(8.0, 0.0)),
                            0.0,
                            t.line.color(),
                        );
                        ui.add_space(6.0);
                    }
                    if menu_row(ui, &t, item).clicked() {
                        chosen = Some(item.action.clone());
                    }
                }
            });
        match chosen {
            // A switch shows no toast: the demo has none for it.
            Some(ProfileAction::Switch(id)) => {
                self.profiles.switch(&id);
            }
            Some(ProfileAction::New) => self.open_new_profile(),
            Some(ProfileAction::Duplicate) => {
                let name = self.profiles.active().name.clone();
                self.dialogs.open(self.name_dialog(
                    PROFILE_DUPLICATE,
                    &format!("Duplicate “{name}”"),
                    DUPLICATE_PROFILE_BODY,
                    "Duplicate",
                    format!("{name} copy"),
                    None,
                ));
            }
            Some(ProfileAction::Rename) => {
                let name = self.profiles.active().name.clone();
                self.dialogs.open(self.name_dialog(
                    PROFILE_RENAME,
                    "Rename profile",
                    "",
                    "Rename",
                    name.clone(),
                    Some(name),
                ));
            }
            Some(ProfileAction::Delete) => {
                let (title, body, action) = self.profiles.delete_confirm_text();
                self.dialogs
                    .open(Dialog::confirm(PROFILE_DELETE, title, body, action).danger());
            }
            None => {}
        }
    }

    /// The rows of the profile menu. A profile carries the "not tested" note only when the setup it holds passed no
    /// stability test: the active Profile's record against the setup the Mods page shares, and another Profile's own
    /// record, which is what the shell knows of it.
    fn menu_items(&self, busy: bool) -> Vec<MenuItem> {
        let active = self.profiles.active().id.as_str();
        let live = self.shell.stability.as_ref();
        let setup = self
            .shell
            .mod_setup
            .as_ref()
            .map(raul_core::stability::signature);
        let stored = &self.per_profile;
        let untested = |id: &str| -> bool {
            if id == active {
                return match (live, &setup) {
                    (Some(record), Some(signature)) => !record.is_known_stable(signature),
                    // The Mods page has not shared this Profile's setup yet: a passing test is all the shell knows.
                    (Some(record), None) => record.last_stable().is_none(),
                    (None, _) => true,
                };
            }
            stored
                .get(id)
                .is_none_or(|data| data.stability.last_stable().is_none())
        };
        self.profiles.menu(busy, untested)
    }

    /// A name dialog for a profile, checked against the profiles' names.
    fn name_dialog(
        &self,
        id: &'static str,
        title: &str,
        body: &str,
        action: &str,
        value: String,
        current: Option<String>,
    ) -> Dialog {
        let field = NameField {
            label: "Name".to_owned(),
            value,
            existing: self
                .profiles
                .list()
                .iter()
                .map(|p| p.name.clone())
                .collect(),
            current,
            named: Named::Profile,
        };
        Dialog::name(
            id,
            title,
            Some(body).filter(|b| !b.is_empty()),
            action,
            field,
        )
    }

    /// Makes every profile of the window a profile of the Instance, when the Instance is there and the window's
    /// profiles or the Instance changed since the last check (the start-up included). A profile the Instance lacks
    /// is made; one that cannot be made is a toast, and the check is not repeated until the list changes.
    fn back_profiles(&mut self) {
        let Some(root) = self.shell.instance.clone() else {
            return;
        };
        let names: Vec<String> = self
            .profiles
            .list()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        if self
            .backed
            .as_ref()
            .is_some_and(|(r, n)| *r == root && *n == names)
        {
            return;
        }
        for (name, why) in raul_ui_service::profile_backing::ensure_all(Path::new(&root), &names) {
            self.shell.toast(format!("{name} could not be made: {why}"));
        }
        self.backed = Some((root, names));
    }

    /// Runs `change` against the Instance the window shows, with a toast for its refusal. Nothing when no Instance
    /// is shown: the profile is then made when one is.
    fn in_instance(&mut self, change: impl FnOnce(&Path) -> Result<(), String>) {
        let Some(root) = self.shell.instance.clone() else {
            return;
        };
        if let Err(why) = change(Path::new(&root)) {
            self.shell.toast(why);
        }
    }

    /// Acts on the answers of the profile dialogs. Each change is made in the Instance too; only a failure and a
    /// removal say so in a toast, as the demo does.
    fn profile_answers(&mut self) {
        use raul_ui_service::profile_backing as backing;
        if let Some(name) = self.dialogs.take_name(PROFILE_NEW) {
            let id = fresh_profile_id(&self.profiles);
            if self.profiles.create(&name, id).is_ok() {
                let made = name.clone();
                self.in_instance(|root| backing::ensure(root, &made));
            }
        }
        if let Some(name) = self.dialogs.take_name(PROFILE_DUPLICATE) {
            let id = fresh_profile_id(&self.profiles);
            let from = self.profiles.active().id.clone();
            let from_name = self.profiles.active().name.clone();
            if self.profiles.duplicate(&name, id.clone()).is_ok() {
                self.copied = Some((id, from));
                let made = name.clone();
                self.in_instance(|root| backing::copy(root, &from_name, &made));
            }
        }
        if let Some(name) = self.dialogs.take_name(PROFILE_RENAME) {
            let old = self.profiles.active().name.clone();
            if self.profiles.rename(&name).is_ok() {
                let new = name.clone();
                self.in_instance(|root| backing::rename(root, &old, &new));
            }
        }
        if self.dialogs.take_answer(PROFILE_DELETE) == Some(Answer::Confirmed) {
            let gone = self.profiles.active().name.clone();
            if let Some(toast) = self.profiles.delete_active() {
                self.shell.toast(toast);
                let next = self.profiles.active().name.clone();
                self.in_instance(|root| backing::delete(root, &gone, Some(&next)));
            }
        }
        for id in [PROFILE_NEW, PROFILE_DUPLICATE, PROFILE_RENAME] {
            let _ = self.dialogs.take_answer(id);
        }
    }

    /// Gives the active profile the name the setup wizard chose, in the window and in the Instance the wizard made. The
    /// wizard names that Instance itself, since the window may not have looked it up yet.
    fn apply_wizard_name(&mut self, profile: &str) {
        let Some((instance, name)) = self.shell.rename_profile.take() else {
            return;
        };
        if name == profile || self.profiles.rename(&name).is_err() {
            return;
        }
        if let Err(why) =
            raul_ui_service::profile_backing::rename(Path::new(&instance), profile, &name)
        {
            self.shell.toast(why);
        }
    }

    /// The toast layer (F-OVERLAY-01): the visible toasts stacked at the bottom centre, ticked by the frame's time.
    /// The next frame is asked for at the next deadline, so nothing repaints while the toasts are still.
    fn toast_layer(&mut self, ctx: &egui::Context) {
        let now = self.shell.now;
        let toasts = &mut self.shell.toasts;
        toasts.set_dialog_open(self.dialogs.is_open(), now);
        toasts.tick(now);
        let t = self.tokens;
        let items: Vec<(u64, String, Option<String>)> = toasts
            .visible()
            .iter()
            .map(|x| {
                (
                    x.id,
                    x.text.clone(),
                    x.undo.as_ref().map(|u| u.label.clone()),
                )
            })
            .collect();
        let mut dismissed = None;
        let mut undone = None;
        // The job's own page has its progress and Cancel on it: the snackbar is for every other page.
        let view = self.view;
        let mut running = self.running();
        running.retain(|r| r.view != view);
        let mut go_to = None;
        let mut stack = 0.0_f32;
        // One width for the whole stack: the widest content on one row, up to the maximum.
        let width = snackbar_width(
            ctx,
            running.iter().map(|job| job_natural_width(ctx, job)).chain(
                items
                    .iter()
                    .map(|(_, text, undo)| toast_natural_width(ctx, text, undo.is_some())),
            ),
        );
        if !items.is_empty() || !running.is_empty() {
            let shown = egui::Area::new(egui::Id::unique("toasts"))
                .order(egui::Order::Tooltip)
                .anchor(
                    egui::Align2::CENTER_BOTTOM,
                    egui::vec2(0.0, -(FOOT_HEIGHT + 8.0)),
                )
                .show(ctx, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for job in &running {
                        job_snackbar(ui, &t, width, job, &mut go_to);
                    }
                    for (id, text, undo) in &items {
                        toast_row(
                            ui,
                            &t,
                            width,
                            (*id, text, undo.is_some()),
                            &mut dismissed,
                            &mut undone,
                        );
                    }
                });
            stack = shown.response.rect.height();
            ctx.data_mut(|d| d.insert_temp(crate::pages::home::toast_width_id(), width));
        } else {
            ctx.data_mut(|d| d.remove_temp::<f32>(crate::pages::home::toast_width_id()));
        }
        if let Some(view) = go_to {
            self.shell.go_to = Some(view);
        }
        if !running.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        // The snackbar of the untested notice sits above the toasts: it reads this next frame.
        ctx.data_mut(|d| d.insert_temp(crate::pages::home::toast_stack_id(), stack));
        if let Some(id) = dismissed {
            self.shell.toasts.dismiss(id);
        }
        if let Some(id) = undone {
            let targets = self.shell.toasts.undo(id);
            self.shell.undone.extend(targets);
        }
        if let Some(deadline) = self.shell.toasts.next_deadline() {
            let wait = (deadline - now).max(0.0) + 0.02;
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        if dismissed.is_some() || undone.is_some() {
            ctx.request_repaint();
        }
    }

    /// The long jobs that run now, whichever page runs them: the one source of the sidebar's spinners and of the
    /// snackbars. A job whose Cancel was pressed, or that has ended, is not listed.
    fn running(&self) -> Vec<Running> {
        let mut all = Vec::new();
        for page in &self.pages {
            for job in page.running_jobs() {
                let seen = self.jobs.table().get(job.id);
                if self.jobs.is_over(job.id)
                    || seen.is_some_and(|j| matches!(j.state, JobState::Cancelling))
                {
                    continue;
                }
                all.push(Running {
                    label: job.label,
                    view: page.view(),
                    // The stability test's page shows the share the shell keeps for it: the snackbar says the same.
                    fraction: if page.view() == View::Page(PageId::Stability)
                        && self.shell.stability_running.is_some()
                    {
                        self.shell.stability_running
                    } else {
                        seen.and_then(|j| {
                            j.total.filter(|total| *total > 1).map(|total| {
                                #[allow(clippy::cast_precision_loss)]
                                let share = j.done.min(total) as f32 / total as f32;
                                share
                            })
                        })
                    },
                    phase: seen.map_or_else(String::new, |j| j.phase.trim().to_owned()),
                });
            }
        }
        all
    }

    /// What the window would stop if it quit now: the names of the long jobs and of the game.
    fn quit_running(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .pages
            .iter()
            .flat_map(|p| p.running_jobs())
            .filter(|j| !self.jobs.is_over(j.id))
            .map(|j| j.label.to_owned())
            .collect();
        if self.shell.playing_since.is_some() || self.shell.starting_game {
            names.push(QUIT_THE_GAME.to_owned());
        }
        names
    }

    /// Stops everything that runs: every long job a page lists, the game, and any other job of the table. The jobs end
    /// on their own threads (a program is asked to end, then forced after the runner's grace); the window waits for
    /// them in [`App::quit_flow`].
    fn stop_everything(&mut self, ctx: &egui::Context) {
        let tokens = self.tokens;
        for page in &mut self.pages {
            page.quitting();
            let ids: Vec<JobId> = page.running_jobs().iter().map(|j| j.id).collect();
            for id in ids {
                let mut cx = PageCx {
                    tokens: &tokens,
                    shell: &mut self.shell,
                    dialogs: &mut self.dialogs,
                    jobs: &mut self.jobs,
                    repaint: Some(ctx.clone()),
                };
                page.cancel_running(id, &mut cx);
            }
        }
        // Whatever a page did not list (an install, a check): the table's own Cancel.
        let rest: Vec<JobId> = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| matches!(j.state, JobState::Running) && j.cancellable)
            .map(|j| j.id)
            .collect();
        for id in rest {
            let _ = self.jobs.cancel(id);
        }
        if self.shell.playing_since.is_some() {
            // Home sends `raul run stop`, which lets the game flush its saves.
            self.shell.stop_requested = true;
        }
        self.shell.status = Some(QUIT_STOPPING.to_owned());
        ctx.request_repaint();
    }

    /// Whether nothing the quit stops runs any more.
    fn quiet(&self) -> bool {
        self.jobs.in_flight() == 0
            && self.shell.playing_since.is_none()
            && self.quit_running().is_empty()
    }

    /// Quitting in any way stops every running job first. The close of the window (the button, Alt+F4) asks when
    /// something would be stopped; a signal (SIGTERM, SIGINT, a logout) stops without asking. The window closes once
    /// the jobs have ended, or [`QUIT_WAIT`] has passed.
    fn quit_flow(&mut self, ctx: &egui::Context) {
        let asked = ctx.input(|i| i.viewport().close_requested());
        if crate::signalled() && !matches!(self.quit, Quit::Stopping(_) | Quit::Closing) {
            if self.quit == Quit::Asking {
                self.dialogs.answer(Answer::Closed);
                let _ = self.dialogs.take_answer(QUIT_ASK);
            }
            self.start_stopping(ctx);
            return;
        }
        match self.quit {
            Quit::Idle if asked => {
                let running = self.quit_running();
                if running.is_empty() {
                    self.quit = Quit::Closing;
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.dialogs.open(
                        Dialog::confirm(QUIT_ASK, QUIT_TITLE, quit_body(&running), QUIT_ACTION)
                            .danger(),
                    );
                    self.quit = Quit::Asking;
                }
            }
            Quit::Asking => match self.dialogs.take_answer(QUIT_ASK) {
                Some(Answer::Confirmed) => self.start_stopping(ctx),
                Some(Answer::Closed) => self.quit = Quit::Idle,
                None => {
                    if asked {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                }
            },
            Quit::Stopping(since) => {
                if asked {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                if self.quiet() || since.elapsed() >= QUIT_WAIT {
                    self.quit = Quit::Closing;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
            Quit::Idle | Quit::Closing => {}
        }
    }

    /// Starts the stop that a quit begins with.
    fn start_stopping(&mut self, ctx: &egui::Context) {
        self.quit = Quit::Stopping(std::time::Instant::now());
        self.stop_everything(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        ctx.request_repaint();
    }

    /// Whether a quit is under way (a test reads it).
    #[must_use]
    pub fn quitting(&self) -> bool {
        matches!(self.quit, Quit::Stopping(_) | Quit::Closing)
    }

    /// The undo targets of toasts whose Undo was pressed and which nothing has read yet.
    pub fn take_undone(&mut self) -> Vec<UndoTarget> {
        std::mem::take(&mut self.shell.undone)
    }

    /// Why Play is blocked: what a page said, or that there is no game folder.
    fn play_block(&self) -> Option<msg::ErrorText> {
        self.shell
            .play_blocked
            .or(if self.shell.new_vegas.is_none() {
                Some(msg::PLAY_NO_GAME)
            } else {
                None
            })
    }

    /// Play: blocked, it explains why and offers the fix (UI-RULES G3); otherwise Home starts the game.
    fn play(&mut self, blocked: Option<msg::ErrorText>) {
        if let Some(why) = blocked {
            self.dialogs.open(
                Dialog::confirm(
                    "play-blocked",
                    msg::PLAY_BLOCKED_TITLE,
                    why.detail,
                    msg::PAGE_SETTINGS,
                )
                .with_error(why),
            );
        } else {
            self.shell.play_requested = true;
            self.view = View::Page(PageId::Home);
        }
    }

    /// Acts on the shell's own dialogs.
    fn answers(&mut self) {
        if self.dialogs.take_answer("play-blocked") == Some(Answer::Confirmed) {
            self.view = View::Page(PageId::Settings);
        }
        let _ = self.dialogs.take_answer("about");
        self.profile_answers();
    }

    fn nav(&mut self, ui: &mut egui::Ui, narrow: bool) {
        let t = self.tokens;
        let facts = self.facts();
        let busy: Vec<PageId> = self.running().iter().map(|r| header_icon(r.view)).collect();
        let draw = |ui: &mut egui::Ui, app: &mut App| {
            for group in [Group::Play, Group::Mods, Group::System] {
                if !narrow {
                    nav_group_label(ui, &t, group_title(group));
                }
                for page in PageId::ALL.into_iter().filter(|p| p.group() == group) {
                    let view = View::Page(page);
                    let attention = app
                        .pages
                        .iter()
                        .find(|p| p.view() == view)
                        .and_then(|p| p.attention());
                    let badge = nav_badge(page, attention.as_ref(), &facts);
                    let title = page_title(page);
                    let working = busy.contains(&page);
                    if nav_entry(
                        ui,
                        &t,
                        title,
                        page,
                        app.view == view,
                        (badge, working),
                        !narrow,
                    )
                    .clicked()
                    {
                        app.view = view;
                    }
                }
            }
        };
        if narrow {
            ui.horizontal_wrapped(|ui| draw(ui, self));
        } else {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                draw(ui, self);
            });
        }
    }

    fn content(&mut self, ui: &mut egui::Ui) {
        let t = self.tokens;
        let view = self.view;
        let facts = self.facts();
        self.sync_active_profile();
        let Some(page) = self.pages.iter_mut().find(|p| p.view() == view) else {
            return;
        };
        let page: &mut dyn Page = page.as_mut();
        let mut cx = PageCx {
            tokens: &t,
            shell: &mut self.shell,
            dialogs: &mut self.dialogs,
            jobs: &mut self.jobs,
            repaint: Some(ui.ctx().clone()),
        };
        Self::take_task(&mut self.task_wait, ui, page, view, &mut cx);
        let full = ui.max_rect();
        let (shown_line, chip) = Self::page_header(ui, page, view, &facts, &mut cx);
        // The body starts under the header, so the page draws there.
        let side = egui::vec2(gutter(full, view), 0.0);
        Self::page_body(ui, shown_line.bottom, page, side, &mut cx);
        let action = widgets::action_bar(ui, full, &t, |ui| page.tools(ui, &mut cx));
        let unsaved = cx.shell.unsaved.as_mut();
        crate::changes::bar(ui, full, &t, action, unsaved, view);
        // The header is drawn before the page, so a state the page changed while drawing shows in the next frame:
        // ask for it, or the line under the title keeps the old state until the person moves the mouse.
        if page.state_line() != shown_line.line {
            ui.ctx().request_repaint();
        }
        if let Some(chip) = chip {
            self.profile_menu(&chip);
        }
    }

    /// Keeps [`ShellState`]'s names of the active profile current, and the wizard's name with it.
    fn sync_active_profile(&mut self) {
        let profile = self.profiles.active().name.clone();
        self.shell.active_profile.clone_from(&profile);
        self.shell.profile_names = self
            .profiles
            .list()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        self.apply_wizard_name(&profile);
    }

    /// The palette's task goes to the page it opened. A page that is still reading takes it a frame or two later;
    /// one that still cannot run it says so, so the action never vanishes without a word.
    fn take_task(
        task_wait: &mut Option<(View, u32)>,
        ui: &mut egui::Ui,
        page: &mut dyn Page,
        view: View,
        cx: &mut PageCx<'_>,
    ) {
        let Some(task) = cx.shell.task.clone() else {
            return;
        };
        if page.palette_task(&task, cx) {
            cx.shell.task = None;
            *task_wait = None;
        } else {
            let waited = match task_wait {
                Some((for_view, frames)) if *for_view == view => (*frames).saturating_add(1),
                _ => 1,
            };
            if waited > TASK_WAIT_FRAMES {
                cx.shell.task = None;
                *task_wait = None;
                cx.shell.toast(TASK_NOT_NOW);
            } else {
                *task_wait = Some((view, waited));
                ui.ctx().request_repaint();
            }
        }
    }

    /// Draws the page's header: its state line, and the chip of the profile menu when there is one. Answers with the
    /// state line it showed, so a later change asks for a repaint, and the chip to open the profile menu on.
    fn page_header(
        ui: &mut egui::Ui,
        page: &mut dyn Page,
        view: View,
        facts: &NavFacts,
        cx: &mut PageCx<'_>,
    ) -> (HeaderLine, Option<egui::Response>) {
        let full = ui.max_rect();
        let side = egui::vec2(gutter(full, view), 0.0);
        // The header (product rule 7): title and one status phrase; the page's buttons are in the action bar.
        let mut line = HeaderLine {
            line: String::new(),
            bottom: full.top(),
        };
        let mut chip = None;
        let header = egui::Rect::from_min_max(
            full.min + egui::vec2(gutter(full, view), CONTENT_TOP),
            full.max - side,
        );
        let used = ui
            .scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
                // The gap below the header is exactly `HEADER_GAP`: no item spacing is added to it.
                ui.spacing_mut().item_spacing.y = 0.0;
                line.line = page.state_line();
                let parts = page.state_parts();
                let icon = header_icon(view);
                // The wizard has no page header: its step is in the top bar and the step bar is its own.
                if view != View::Flow(Flow::Setup) {
                    chip = widgets::page_header(
                        ui,
                        &widgets::PageHeader {
                            page: icon,
                            icon: match view {
                                View::Flow(Flow::Ttw) => Some(Icon::Ttw),
                                // The fine-tune page wears the sliders, the demo's `farset` header.
                                View::Flow(Flow::LodSettings) => Some(Icon::Sliders),
                                _ => None,
                            },
                            parts: &parts,
                            title: page.title(),
                            sub: &line.line,
                            status: page.state_tone(),
                            // While a test runs the Stability tests page says so in its one chip.
                            pill: if view == View::Page(PageId::Stability)
                                && cx.shell.stability_running.is_some()
                                && facts.enabled_mods.is_some_and(|n| n > 0)
                            {
                                Some((widgets::Tone::Warn, crate::pages::mods_test::TESTING_NOW))
                            } else {
                                header_pill(view, facts)
                            },
                            profile: None,
                        },
                    );
                }
                ui.add_space(if view == View::Flow(Flow::Setup) {
                    crate::layout::WIZARD_MARGIN_TOP - CONTENT_TOP
                } else {
                    crate::layout::HEADER_GAP
                });
                page.pinned(ui, cx);
            })
            .response
            .rect;
        line.bottom = used.bottom();
        (line, chip)
    }

    /// Draws the page's own view under its header, which ended at `top`.
    fn page_body(
        ui: &mut egui::Ui,
        top: f32,
        page: &mut dyn Page,
        side: egui::Vec2,
        cx: &mut PageCx<'_>,
    ) {
        let full = ui.max_rect();
        let body = egui::Rect::from_min_max(egui::pos2(full.left(), top), full.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            let viewport = body.height();
            let out = egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_viewport(ui, |ui, view| {
                    // Where the page's room ends, measured from the viewport and not from the scrolled content, so a
                    // page that fills the window never feeds its own height back into the scroll area.
                    let bar = crate::layout::ABAR_BOTTOM + crate::layout::ABAR_HEIGHT;
                    let bottom = ui.max_rect().top() + view.height() - bar;
                    crate::layout::set_page_bottom(ui.ctx(), bottom);
                    let inner = ui.max_rect().shrink2(side);
                    let drawn = ui
                        .scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                            page.ui(ui, cx);
                        })
                        .response
                        .rect;
                    // The room after the last block is for scrolling it clear of the action bar. A page whose last
                    // block ends above the bar has no use for it, so it does not scroll into empty space. The item
                    // spacing comes before the space.
                    let used = drawn.bottom() - ui.min_rect().top();
                    if used > viewport - bar {
                        ui.add_space((CONTENT_BOTTOM - ui.spacing().item_spacing.y).max(0.0));
                    }
                    drawn.bottom()
                });
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::unique(PAGE_SCROLL_PROBE),
                    PageScroll {
                        content_height: out.content_size.y,
                        drawn_bottom: out.inner,
                        content_top: out.inner_rect.top(),
                        viewport_height: out.inner_rect.height(),
                    },
                );
            });
            #[cfg(not(test))]
            let _ = out;
        });
    }

    /// The status bar's live text, from what really runs: the game Home started, the LOD build with its share
    /// done, or the newest job with what it is doing and how far it is (the demo's footer line). `None` when nothing
    /// runs.
    fn live_status(&self) -> Option<String> {
        if let Some(since) = self.shell.playing_since {
            return Some(format!(
                "{} · {} · {}",
                msg::PLAYING,
                self.profiles.active().name,
                raul_core::playtime::duration_text(since.elapsed().as_secs())
            ));
        }
        // A quiet job is a follow-up its page shows itself (the check after a Nexus save, say): the footer keeps
        // naming what the action before it did rather than that job (see `Jobs::quieten`).
        if self.jobs.in_flight() == 0 {
            return None;
        }
        let jobs = self.jobs.table().jobs();
        // A job on its way out says where the Cancel went: that note is worth more than the line for the work.
        if jobs.iter().any(|j| matches!(j.state, JobState::Cancelling))
            && let Some(note) = &self.shell.status
        {
            return Some(note.clone());
        }
        // A LOD build that started but has not reported yet is not in the table; it is named all the same, rather than
        // left as unnamed work or hidden behind another job's line.
        if let Some(id) = self.shell.lod_job
            && self.jobs.table().get(id).is_none()
            && !self.jobs.is_over(id)
        {
            let line = format!("{}…", msg::BUILDING_LOD);
            return Some(with_more(line, running_jobs(jobs).len()));
        }
        if let Some(line) = footer_line(jobs, self.shell.lod_job) {
            return Some(line);
        }
        // A job that started but whose first event is not in the table yet.
        (self.jobs.in_flight() > 0).then(|| msg::WORKING.to_owned())
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        let t = self.tokens;
        let doing = if self.shell.status_error.is_none() {
            self.live_status()
        } else {
            None
        };
        let busy = doing.is_some();
        if busy {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        let status = doing.unwrap_or_else(|| {
            self.shell
                .status
                .clone()
                .unwrap_or_else(|| msg::READY.to_owned())
        });
        // A status line that reports a failure is an error surface too: it can be selected and copied.
        let failed = self.shell.status_error;
        // During setup the bar says "Setup", or "Working…" while a job runs, and has no About or Shortcuts (demo).
        let wizard = self.view == View::Flow(Flow::Setup);
        let status = if wizard && failed.is_none() {
            (if self.jobs.in_flight() > 0 {
                msg::WORKING
            } else {
                msg::FLOW_SETUP
            })
            .to_owned()
        } else {
            status
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if !wizard && shortcuts_button(ui, &t).clicked() {
                self.overlays.open_shortcuts();
            }
            if let Some(why) = failed
                && ui.button(msg::COPY_DETAILS).clicked()
            {
                ui.ctx()
                    .copy_text(copy_text(why.what, why.what, why.detail));
            }
            // What is left of the line is the status: the dot and its text, cut short rather than pushed out.
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let dot_colour = if failed.is_some() {
                    t.err.color()
                } else if busy {
                    t.accent.color()
                } else {
                    t.ok.color()
                };
                let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, dot_colour);
                let colour = if failed.is_some() {
                    t.err.color()
                } else {
                    t.muted.color()
                };
                let line = ui.add(
                    egui::Label::new(RichText::new(status).size(13.8).color(colour))
                        .truncate()
                        .selectable(failed.is_some()),
                );
                if let Some(why) = failed {
                    line.on_hover_text(why.detail);
                }
            });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // However the window ends (a quit that skipped the dialog, the system closing it), what still runs is asked
        // to end and given a moment; whatever is left ends with the window (raul_runner::exit_with_owner).
        if !self.quiet() {
            self.stop_everything(&egui::Context::default());
            let _ = self.jobs.wait_all(std::time::Duration::from_secs(3));
        }
        // Every frame saved its changes; this tries again what a failed write left.
        if let (Some(store), Some(state)) = (&mut self.store, &self.latest) {
            store.save(state);
        }
    }
}

/// The About dialog: what the Toolbox is, its own version, and every bundled asset with its licence (UI-RULES L1).
pub fn about() -> Dialog {
    let mut body = vec![
        msg::ABOUT_BODY.to_owned(),
        format!("{} {}", msg::ABOUT_VERSION, raul_core::build_info::label()),
        msg::ABOUT_ASSETS.to_owned(),
    ];
    body.extend(
        crate::fonts::NOTICES
            .iter()
            .map(|n| format!("{}, {}, {}", n.name, n.license, n.source)),
    );
    Dialog::info("about", msg::ABOUT_TITLE, body)
}

/// The Instance a `raul config get instance --json` document names: `Some(None)` when it is not set, `None` when
/// the output is not such a document, carries an error or has no `instance` entry (the shell then keeps what it
/// had).
pub fn instance_of(stdout: &str) -> Option<Option<String>> {
    let doc: serde_json::Value = serde_json::from_str(stdout).ok()?;
    if doc.get("contract").and_then(serde_json::Value::as_str) != Some("raul-config")
        || doc
            .get("schema_version")
            .and_then(serde_json::Value::as_u64)
            != Some(1)
        || !doc.get("error").is_none_or(serde_json::Value::is_null)
    {
        return None;
    }
    let entry = doc
        .get("entries")?
        .as_array()?
        .iter()
        .find(|e| e.get("key").and_then(serde_json::Value::as_str) == Some("instance"))?;
    match entry.get("value")? {
        serde_json::Value::Null => Some(None),
        serde_json::Value::String(path) => Some(Some(path.clone())),
        _ => None,
    }
}

/// The footer's line for the work that runs (the demo's `footHTML`): [`jobs_line`], with the number of jobs beside
/// the LOD build when it is the one named. `None` when nothing runs.
fn footer_line(jobs: &[JobView], lod: Option<JobId>) -> Option<String> {
    let line = jobs_line(jobs, lod)?;
    let running = running_jobs(jobs);
    if running.iter().any(|j| Some(j.id) == lod) {
        return Some(with_more(line, running.len() - 1));
    }
    Some(line)
}

/// A long job as the sidebar and the snackbar show it.
struct Running {
    label: &'static str,
    /// The page that runs it, which Go to opens.
    view: View,
    /// How far it is, when it has said.
    fraction: Option<f32>,
    /// What it is doing now, when it says.
    phase: String,
}

/// The narrowest snackbar: the old fixed width, kept so a short toast does not shrink to nothing.
const SNACKBAR_MIN_WIDTH: f32 = 440.0;
/// The frame's side margins (12 left, 8 right): what a snackbar's content is narrower than the snackbar.
const TOAST_PADDING: f32 = 20.0;
/// The first column of every snackbar: its 28 point indicator disc and the gap before the words.
const INDICATOR_COLUMN: f32 = 38.0;
/// The widest snackbar before its words wrap.
const SNACKBAR_MAX_WIDTH: f32 = 720.0;
/// The space kept free at each side of the window.
const SNACKBAR_MARGIN: f32 = 16.0;

/// The width of every snackbar in the stack: the widest `natural` width, between the minimum and the maximum (which
/// is smaller in a narrow window). Only a text longer than that wraps.
fn snackbar_width(ctx: &egui::Context, natural: impl Iterator<Item = f32>) -> f32 {
    let cap = SNACKBAR_MAX_WIDTH.min(ctx.content_rect().width() - 2.0 * SNACKBAR_MARGIN);
    let widest = natural.fold(0.0_f32, f32::max);
    widest.clamp(SNACKBAR_MIN_WIDTH.min(cap), cap.max(1.0))
}

/// How wide `text` is on one line, in the body font.
fn one_line_width(ctx: &egui::Context, text: &str) -> f32 {
    let font = egui::TextStyle::Body.resolve(&ctx.global_style());
    ctx.layer_painter(egui::LayerId::background())
        .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
        .size()
        .x
}

/// The width a toast needs for its text on one row: the margins, the text, Undo when it has one and the close X.
fn toast_natural_width(ctx: &egui::Context, text: &str, undo: bool) -> f32 {
    let undo = if undo { 80.0 } else { 0.0 };
    TOAST_PADDING + INDICATOR_COLUMN + one_line_width(ctx, text) + 16.0 + undo + 32.0 + 8.0
}

/// The width a job snackbar needs for its words on one row: the margins, the words, Cancel and Go to.
fn job_natural_width(ctx: &egui::Context, job: &Running) -> f32 {
    TOAST_PADDING + INDICATOR_COLUMN + one_line_width(ctx, &job_words(job)) + 16.0 + 140.0
}

/// What a job snackbar says: the job and how far it is, or its step when the length is not known.
fn job_words(job: &Running) -> String {
    match (job.fraction, job.phase.as_str()) {
        (Some(f), _) => format!("{} · {:.0} %", job.label, f.clamp(0.0, 1.0) * 100.0),
        (None, "") => job.label.to_owned(),
        (None, step) => format!("{} · {step}", job.label),
    }
}

/// The icon of a job's snackbar and the words of its button, by the page that runs the job.
fn job_look(view: View) -> (Icon, &'static str) {
    match view {
        View::Page(PageId::Stability) => (Icon::Flask, "Show test"),
        View::Page(PageId::Benchmarks) => (Icon::Bolt, "Show benchmark"),
        View::Page(PageId::SideBySide) => (Icon::Camera, "Show pictures"),
        View::Page(PageId::Lod) => (Icon::Lod, "Show LOD"),
        View::Page(PageId::Collections) => (Icon::Box, "Show collection"),
        _ => (Icon::Dl, "Show install"),
    }
}

/// The frame of a toast and of a job snackbar: the same fill, corners and shadow.
pub(crate) fn toast_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.sel.color())
        .corner_radius(14)
        .inner_margin(egui::Margin {
            left: 12,
            right: 8,
            top: 8,
            bottom: 8,
        })
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: egui::Color32::from_black_alpha(120),
        })
}

/// Whether a toast reports a failure, so its indicator is the error mark.
fn toast_failed(text: &str) -> bool {
    let low = text.to_lowercase();
    ["could not", "couldn't", "failed", "error"]
        .iter()
        .any(|w| low.contains(w))
}

/// The first column of a snackbar: a 28 point disc with a 16 point `icon`, the same place and size in every snackbar.
pub(crate) fn snack_indicator(ui: &mut egui::Ui, t: &Tokens, icon: Icon, colour: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), 14.0, t.raise2.color());
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        icon,
        colour,
    );
}

/// A toast: its words, then Undo when it has one and the close X at the right. `toast` is its id, text and whether it
/// has Undo; the id of the one that was closed or undone goes to `dismissed` or `undone`.
fn toast_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    width: f32,
    toast: (u64, &str, bool),
    dismissed: &mut Option<u64>,
    undone: &mut Option<u64>,
) {
    let (id, text, undo) = toast;
    toast_frame(t).show(ui, |ui| {
        ui.set_width(width - TOAST_PADDING);
        egui::containers::Sides::new().height(32.0).wrap().show(
            ui,
            |ui| {
                let (icon, colour) = if toast_failed(text) {
                    (Icon::Err, t.err.color())
                } else {
                    (Icon::Info, t.muted.color())
                };
                snack_indicator(ui, t, icon, colour);
                ui.add(egui::Label::new(text).wrap());
            },
            |ui| {
                if widgets::snack_close_button(ui).clicked() {
                    *dismissed = Some(id);
                }
                if undo && widgets::small_button(ui, widgets::ButtonKind::Ghost, "Undo").clicked() {
                    *undone = Some(id);
                }
            },
        );
    });
}

/// A snackbar for a running job, one row: its icon, "job · how far" and a button to its page. Cancel and the bar stay
/// on the job's own page.
fn job_snackbar(
    ui: &mut egui::Ui,
    t: &Tokens,
    width: f32,
    job: &Running,
    go_to: &mut Option<View>,
) {
    let (icon, show) = job_look(job.view);
    toast_frame(t).show(ui, |ui| {
        ui.set_width(width - TOAST_PADDING);
        egui::containers::Sides::new().height(32.0).truncate().show(
            ui,
            |ui| {
                snack_indicator(ui, t, icon, t.accent.color());
                ui.add(egui::Label::new(job_words(job)).truncate());
            },
            |ui| {
                if widgets::small_button(ui, widgets::ButtonKind::Ghost, show).clicked() {
                    *go_to = Some(job.view);
                }
            },
        );
    });
}

/// The jobs that have not ended.
fn running_jobs(jobs: &[JobView]) -> Vec<&JobView> {
    jobs.iter()
        .filter(|j| matches!(j.state, JobState::Running | JobState::Cancelling))
        .collect()
}

/// `line`, saying how many `more` jobs run beside the one it names.
fn with_more(line: String, more: usize) -> String {
    if more == 0 {
        return line;
    }
    format!("{line} · {}", JOB_MORE.replace("{n}", &more.to_string()))
}

/// The words for the job the footer names: the LOD build with its share done, or the newest other job with what it is
/// doing, how far it is and how many jobs run beside it. `None` when nothing runs.
fn jobs_line(jobs: &[JobView], lod: Option<JobId>) -> Option<String> {
    let running = running_jobs(jobs);
    let percent = |job: &JobView| {
        job.total
            .filter(|total| *total > 0)
            .map(|total| job.done.min(total) * 100 / total)
    };
    // The LOD build keeps its own words: its page shows the same numbers.
    if let Some(job) = lod.and_then(|id| running.iter().copied().find(|j| j.id == id)) {
        return Some(percent(job).map_or_else(
            || format!("{}…", msg::BUILDING_LOD),
            |p| format!("{} · {p} %", msg::BUILDING_LOD),
        ));
    }
    let newest = *running.last()?;
    let phase = newest.phase.trim();
    let label = if phase.is_empty() {
        msg::WORKING.trim_end_matches('…')
    } else {
        phase
    };
    let newest_line =
        percent(newest).map_or_else(|| format!("{label}…"), |p| format!("{label} · {p} %"));
    Some(with_more(newest_line, running.len() - 1))
}

/// An id no profile has yet.
fn fresh_profile_id(profiles: &Profiles) -> String {
    let mut n = profiles.list().len();
    loop {
        let id = format!("profile-{n}");
        if profiles.get(&id).is_none() {
            return id;
        }
        n += 1;
    }
}

/// The profiles a session starts with: the one setup makes, in memory only.
fn default_profiles() -> Profiles {
    Profiles::new(
        vec![Profile {
            id: "default".to_owned(),
            name: msg::DEFAULT_PROFILE.to_owned(),
            copied_from: None,
        }],
        "default".to_owned(),
    )
}

/// What a sidebar item's badge shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavBadge {
    /// A count pill in a tone.
    Count(widgets::Tone, usize),
    /// The icon-only dot of an available update.
    Update,
}

/// The badge of a sidebar page (F-SHELL-05), from what the app really knows and nothing else.
///
/// * Home and Installed: none.
/// * System: the blue update arrow once the update check found a newer release.
/// * Load order: what the page reports (missing masters, out of order, an untested change); until the page has
///   read, the load order errors that Home read.
/// * Every other page: what the page reports as needing attention; a count of zero shows nothing.
pub fn nav_badge(
    page: PageId,
    attention: Option<&Attention>,
    facts: &NavFacts,
) -> Option<NavBadge> {
    let count = attention.filter(|a| a.count > 0).map(|a| {
        NavBadge::Count(
            severity_tone(a.severity),
            usize::try_from(a.count).unwrap_or(usize::MAX),
        )
    });
    match page {
        PageId::Home | PageId::Mods => None,
        PageId::Versions => facts.update_available.then_some(NavBadge::Update),
        PageId::ProfileVersions => (facts.unsaved_changes > 0)
            .then_some(NavBadge::Count(widgets::Tone::Warn, facts.unsaved_changes)),
        PageId::LoadOrder => count.or_else(|| {
            facts
                .order_errors
                .filter(|n| *n > 0)
                .map(|n| NavBadge::Count(widgets::Tone::Warn, n))
        }),
        PageId::Stability => count.or_else(|| {
            // An untested setup (a failed run records no pass, so it stays untested) wears a warning until a
            // passing run matches the setup.
            (facts.enabled_mods.is_some_and(|n| n > 0) && facts.known_stable == Some(false))
                .then_some(NavBadge::Count(widgets::Tone::Warn, 1))
        }),
        _ => count,
    }
}

/// The state line a page's header showed, and where the header ended, so the body starts under it and a change the
/// page made while drawing can be seen on the next frame.
struct HeaderLine {
    /// The state line the header showed.
    line: String,
    /// The bottom of the header, where the page's body starts.
    bottom: f32,
}

/// The wizard's column is centred, at most `WIZARD_WIDTH` wide (the demo's `.wiz .inner`).
fn gutter(full: egui::Rect, view: View) -> f32 {
    if view == View::Flow(Flow::Setup) {
        ((full.width() - WIZARD_WIDTH) / 2.0).max(CONTENT_SIDE)
    } else {
        CONTENT_SIDE
    }
}

/// The status pill at the right of a page header: "Not tested yet" on the pages about the mod setup once a mod is
/// switched on, or "Tested stable" when the Mods page reports that this exact setup passed a stability test.
pub fn header_pill(view: View, facts: &NavFacts) -> Option<(widgets::Tone, &'static str)> {
    let about_setup = matches!(
        view,
        View::Page(PageId::Mods | PageId::LoadOrder | PageId::Stability)
    );
    if !(about_setup && facts.enabled_mods.is_some_and(|n| n > 0)) {
        return None;
    }
    if facts.known_stable == Some(true) {
        Some((widgets::Tone::Ok, msg::TESTED_STABLE))
    } else {
        Some((widgets::Tone::Warn, msg::NOT_TESTED_YET))
    }
}

/// The page whose icon a view's header draws: a flow wears the icon of the page it belongs to.
fn header_icon(view: View) -> PageId {
    match view {
        View::Page(page) => page,
        View::Flow(Flow::Setup) => PageId::Home,
        View::Flow(Flow::Ttw) => PageId::Mods,
        View::Flow(Flow::LodSettings) => PageId::Lod,
    }
}

/// The icon-only update badge (`.bdg` with an up arrow): a 22 point `info` disc with an arrow.
fn update_dot(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, msg::UPDATE_AVAILABLE));
    ui.painter().rect_filled(rect, 11.0, t.info.color());
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(13.0, 13.0)),
        Icon::Up,
        t.bg.color(),
    );
}

/// One row of the profile menu: a check at the left for the active profile, the label, and the muted note at the
/// right. A row that is not offered (disabled) is dimmed and explains itself.
fn menu_row(ui: &mut egui::Ui, t: &Tokens, item: &MenuItem) -> egui::Response {
    let base = theme::base(ui.ctx());
    let offered = !item.disabled;
    let colour = if item.danger {
        t.err
    } else if offered || item.checked {
        t.text
    } else {
        t.muted
    };
    let label = ui.painter().layout_no_wrap(
        item.label.clone(),
        egui::FontId::proportional(base),
        colour.color(),
    );
    let note = item.note.map(|n| {
        ui.painter().layout_no_wrap(
            n.to_owned(),
            egui::FontId::proportional(base * 16.0 / 14.0 * 0.8),
            t.muted.color(),
        )
    });
    let width = ui.available_width();
    let sense = if offered {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 38.0), sense);
    let response = widgets::hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, offered, item.checked, &item.label)
    });
    if offered && (response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(rect, 10.0, t.sel.color());
    }
    let p = ui.painter();
    let at = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 20.0, rect.center().y),
        egui::vec2(16.0, 16.0),
    );
    if item.checked {
        // The demo's `check` at 16 in the accent: the active profile.
        icons::paint(p, at, Icon::Check, t.accent.color());
    } else {
        widgets::action_icon(p, at, &item.action, colour.color());
    }
    p.galley(
        egui::pos2(rect.left() + 38.0, rect.center().y - label.size().y / 2.0),
        label,
        colour.color(),
    );
    if let Some(note) = note {
        p.galley(
            egui::pos2(
                rect.right() - 12.0 - note.size().x,
                rect.center().y - note.size().y / 2.0,
            ),
            note,
            t.muted.color(),
        );
    }
    response
}

/// The title of a sidebar page.
pub fn page_title(page: PageId) -> &'static str {
    match page {
        PageId::Home => msg::PAGE_HOME,
        PageId::Benchmarks => msg::PAGE_BENCHMARKS,
        PageId::Stability => msg::PAGE_STABILITY,
        PageId::GameSettings => msg::PAGE_GAME_SETTINGS,
        PageId::Mods => msg::PAGE_MODS,
        PageId::Collections => msg::PAGE_COLLECTIONS,
        PageId::LoadOrder => msg::PAGE_LOAD_ORDER,
        PageId::Lod => msg::PAGE_LOD,
        PageId::SideBySide => msg::PAGE_SIDE_BY_SIDE,
        PageId::Versions => msg::PAGE_VERSIONS,
        PageId::ProfileVersions => msg::PAGE_PROFILE_VERSIONS,
        PageId::Doctor => msg::PAGE_DOCTOR,
        PageId::Settings => msg::PAGE_SETTINGS,
    }
}

fn group_title(group: Group) -> &'static str {
    match group {
        Group::Play => msg::GROUP_PLAY,
        Group::Mods => msg::GROUP_MODS,
        Group::System => msg::GROUP_SYSTEM,
    }
}

/// The colour of a severity (UI-RULES C3).
pub fn severity_colour(t: &Tokens, s: Severity) -> Color32 {
    match s {
        Severity::Info => t.info.color(),
        Severity::Warning => t.warn.color(),
        Severity::Problem => t.err.color(),
    }
}

/// The game chip of the top bar: the folder icon, the game's name, and "Not set" in the warning colour while no
/// folder is chosen. The folder itself is in the hover text.
fn setup_entry(ui: &mut egui::Ui, t: &Tokens, what: &str, value: Option<&str>) -> egui::Response {
    let response = top_chip(
        ui,
        t,
        Icon::Folder,
        what,
        None,
        value.is_none().then_some(msg::NOT_SET),
    );
    if let Some(full) = value {
        response.on_hover_text(full)
    } else {
        response
    }
}

/// A sidebar group label (`.navh`): uppercase 11.8, muted, padding 14 10 6.
/// A heading in a menu (`.mh`): small uppercase bold muted text, 8 above, 4 below and 12 in from the left.
fn menu_head(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .size(theme::base(ui.ctx()) * 16.0 / 14.0 * 0.74)
                .family(egui::FontFamily::Name(theme::SEMIBOLD.into()))
                .color(t.muted.color())
                .extra_letter_spacing(0.9),
        );
    });
    ui.add_space(4.0);
}

fn nav_group_label(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .size(11.8)
                .family(egui::FontFamily::Name(theme::SEMIBOLD.into()))
                .color(t.muted.color())
                .extra_letter_spacing(0.9),
        );
    });
    ui.add_space(6.0);
}

/// The tone a severity draws a badge in.
fn severity_tone(s: Severity) -> widgets::Tone {
    match s {
        Severity::Info => widgets::Tone::Info,
        Severity::Warning => widgets::Tone::Warn,
        Severity::Problem => widgets::Tone::Err,
    }
}

/// The icon of a page in the demo's set, the one its sidebar item and its page header both draw.
pub(crate) fn page_icon(page: PageId) -> Icon {
    match page {
        PageId::Home => Icon::Home,
        PageId::Benchmarks => Icon::Bolt,
        PageId::Stability => Icon::Shield,
        PageId::GameSettings => Icon::Sliders,
        PageId::Mods => Icon::Mods,
        PageId::Collections => Icon::Archive,
        PageId::LoadOrder => Icon::Load,
        PageId::Lod => Icon::Lod,
        PageId::SideBySide => Icon::Camera,
        PageId::Versions => Icon::Versions,
        PageId::ProfileVersions => Icon::Clock,
        PageId::Doctor => Icon::Doctor,
        PageId::Settings => Icon::Settings,
    }
}

/// The page's icon, painted in `rect` (the demo's icons, see [`crate::icons`]).
pub(crate) fn nav_icon(p: &egui::Painter, rect: egui::Rect, page: PageId, colour: Color32) {
    icons::paint(p, rect, page_icon(page), colour);
}

/// One sidebar item (`.nav`): 42 high, radius 12, an icon and the label, the badge at the right. The current one
/// is filled `sel` with an `accent` icon. Narrow, the item shrinks to its content and loses the icon.
fn nav_entry(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    page: PageId,
    current: bool,
    (badge, working): (Option<NavBadge>, bool),
    full_width: bool,
) -> egui::Response {
    let base = theme::base(ui.ctx());
    let font = if current {
        egui::FontId::new(base, egui::FontFamily::Name(theme::SEMIBOLD.into()))
    } else {
        egui::FontId::proportional(base)
    };
    let colour = if current { t.text } else { t.muted };
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_owned(), font, colour.color());
    let size = if full_width {
        egui::vec2(ui.available_width(), NAV_HEIGHT)
    } else {
        let badge = if badge.is_some() { 34.0 } else { 0.0 } + if working { 24.0 } else { 0.0 };
        egui::vec2(galley.size().x + 24.0 + badge, 34.0)
    };
    // An id of its own: the automatic one counts what is drawn before it, so a badge that appears above would change
    // it and lose a click between press and release, and the keyboard focus.
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(
        rect,
        egui::Id::unique(("nav-entry", page)),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current, title));
    let p = ui.painter();
    if current {
        p.rect_filled(rect, 12.0, t.sel.color());
    } else if response.hovered() {
        p.rect_filled(rect, 12.0, t.raise.color());
    }
    if response.has_focus() {
        p.rect_stroke(
            rect,
            12.0,
            Stroke::new(1.0, t.accent.color().gamma_multiply(0.75)),
            egui::StrokeKind::Inside,
        );
    }
    let mut x = rect.left() + 12.0;
    if full_width {
        let icon = egui::Rect::from_center_size(
            egui::pos2(x + 9.0, rect.center().y),
            egui::vec2(18.0, 18.0),
        );
        let icon_colour = if current { t.accent } else { t.muted };
        nav_icon(p, icon, page, icon_colour.color());
        x += 18.0 + 12.0;
    }
    p.galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        colour.color(),
    );
    if working {
        // The spinner of a long job that this page runs (the demo's `.jspin`), left of the badge.
        let shift = if badge.is_some() { 34.0 } else { 0.0 };
        let spot = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 10.0 - shift - 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        );
        // A child ui of its own: `Ui::put` would move the column's cursor up to the spinner's bottom, and the next
        // item would start inside this row.
        let mut at = ui.new_child(egui::UiBuilder::new().max_rect(spot));
        at.add(egui::Spinner::new().size(16.0).color(t.accent.color()));
    }
    if let Some(badge) = badge {
        let mut at = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(10.0, 0.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        match badge {
            NavBadge::Count(tone, count) => {
                widgets::badge(&mut at, tone, count);
            }
            NavBadge::Update => update_dot(&mut at, t),
        }
        if badge == NavBadge::Update {
            return response.on_hover_text(msg::UPDATE_AVAILABLE);
        }
    }
    if working {
        return response.on_hover_text(msg::JOB_RUNNING);
    }
    response
}

/// The brand mark: the demo's gear and wrench in the brand colour.
fn brand_mark(ui: &mut egui::Ui, t: &Tokens) {
    icons::show(ui, Icon::App, crate::layout::LOGO_SIZE, t.brand.color());
}

/// A top-bar chip (`.tchip`): 36 high, radius 10, an icon, the `muted` label and an optional `text` value.
fn top_chip(
    ui: &mut egui::Ui,
    t: &Tokens,
    icon: Icon,
    what: &str,
    value: Option<&str>,
    warning: Option<&str>,
) -> egui::Response {
    let base = theme::base(ui.ctx());
    let mut job = egui::text::LayoutJob::default();
    job.append(
        what,
        0.0,
        egui::TextFormat::simple(egui::FontId::proportional(base), t.muted.color()),
    );
    if let Some(v) = value {
        job.append(
            v,
            7.0,
            egui::TextFormat::simple(egui::FontId::monospace(base * 0.9), t.text.color()),
        );
    }
    if let Some(w) = warning {
        job.append(
            w,
            8.0,
            egui::TextFormat::simple(egui::FontId::proportional(base), t.warn.color()),
        );
    }
    let galley = ui.painter().layout_job(job);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + 24.0 + 16.0 + 7.0, 36.0),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, false, what));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 10.0, t.raise2.color());
    }
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 12.0 + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        icon,
        t.muted.color(),
    );
    ui.painter().galley(
        egui::pos2(
            rect.left() + 12.0 + 16.0 + 7.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.muted.color(),
    );
    response
}

/// The palette page of a window page, `None` when the window has no screen for it yet.
fn page_view(page: PalettePage) -> Option<View> {
    let id = match page {
        PalettePage::Home => PageId::Home,
        PalettePage::Mods => PageId::Mods,
        PalettePage::LoadOrder => PageId::LoadOrder,
        PalettePage::Lod => PageId::Lod,
        PalettePage::System => PageId::Versions,
        PalettePage::Settings => PageId::Settings,
        PalettePage::Doctor => PageId::Doctor,
        PalettePage::RealData => return None,
    };
    Some(View::Page(id))
}

/// The footer's "? Shortcuts" button (`.btn.ghost.sm` with a `.kbd`).
fn shortcuts_button(ui: &mut egui::Ui, t: &Tokens) -> egui::Response {
    let label = ui.painter().layout_no_wrap(
        msg::SHORTCUTS.to_owned(),
        egui::FontId::proportional(13.8),
        t.muted.color(),
    );
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(label.size().x + 8.0 + 22.0 + 8.0, 26.0),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, msg::SHORTCUTS));
    let colour = if response.hovered() {
        t.text.color()
    } else {
        t.muted.color()
    };
    let kbd = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 11.0, rect.center().y),
        egui::vec2(22.0, 22.0),
    );
    ui.painter().rect_stroke(
        kbd,
        6.0,
        Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        kbd.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        egui::FontId::monospace(12.5),
        colour,
    );
    ui.painter().galley(
        egui::pos2(kbd.right() + 8.0, rect.center().y - label.size().y / 2.0),
        label,
        colour,
    );
    response
}

/// The search pill (`.srchbtn`): 40 high, at least 240 wide, `bg` fill, the placeholder and the key hint. It is a
/// button that opens the palette.
fn search_pill(ui: &mut egui::Ui, t: &Tokens) -> egui::Response {
    let base = theme::base(ui.ctx());
    let label = ui.painter().layout_no_wrap(
        msg::SEARCH.to_owned(),
        egui::FontId::proportional(base),
        t.muted.color(),
    );
    let hint = ui.painter().layout_no_wrap(
        msg::SEARCH_HINT.to_owned(),
        egui::FontId::monospace(12.5),
        t.muted.color(),
    );
    let (rect, response) = ui.allocate_exact_size(egui::vec2(240.0, 40.0), egui::Sense::click());
    let response = widgets::hand(response);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, false, msg::SEARCH));
    ui.painter().rect_filled(rect, 20.0, t.bg.color());
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            20.0,
            Stroke::new(1.0, t.accent.color().gamma_multiply(0.75)),
            egui::StrokeKind::Inside,
        );
    }
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 14.0 + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        Icon::Search,
        t.muted.color(),
    );
    ui.painter().galley(
        egui::pos2(
            rect.left() + 14.0 + 16.0 + 10.0,
            rect.center().y - label.size().y / 2.0,
        ),
        label,
        t.muted.color(),
    );
    let kbd = egui::Rect::from_center_size(
        egui::pos2(
            rect.right() - 10.0 - f32::midpoint(hint.size().x, 12.0),
            rect.center().y,
        ),
        egui::vec2(hint.size().x + 12.0, hint.size().y + 2.0),
    );
    ui.painter().rect_stroke(
        kbd,
        6.0,
        Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    ui.painter()
        .galley(kbd.center() - hint.size() / 2.0, hint, t.muted.color());
    response
}

/// A hairline across the available width (UI-RULES A2).
pub fn hairline(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.line.color());
}

/// A section label: small uppercase text with the amber bracket tick (UI-RULES A4). The text is stored as written;
/// the uppercase is applied here.
pub fn section_label(ui: &mut egui::Ui, t: &Tokens, text: &str, tick: bool) {
    ui.horizontal(|ui| {
        if tick {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 8.0), egui::Sense::hover());
            let stroke = Stroke::new(2.0, t.brand.color());
            let p = ui.painter();
            p.line_segment([rect.left_bottom(), rect.left_top()], stroke);
            p.line_segment(
                [rect.left_top(), rect.left_top() + egui::vec2(9.0, 0.0)],
                stroke,
            );
        }
        ui.label(
            RichText::new(text.to_uppercase())
                .text_style(theme::section_style())
                .color(t.muted.color())
                .extra_letter_spacing(1.2),
        );
    });
}

/// A primary button: accent fill (UI-RULES T3).
pub fn primary_button<'a>(t: &Tokens, text: &'a str) -> egui::Button<'a> {
    egui::Button::new(
        RichText::new(text)
            .color(t.on_accent.color())
            .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
    )
    .fill(t.accent.color())
    .stroke(Stroke::new(1.0, t.accent.color()))
}

/// A danger button: red text and border (UI-RULES T3).
pub fn danger_button<'a>(t: &Tokens, text: &'a str) -> egui::Button<'a> {
    egui::Button::new(RichText::new(text).color(t.err.color()))
        .fill(t.raise.color())
        .stroke(Stroke::new(1.0, t.err.color()))
}

/// The `raul` command an action runs, in monospace, so it can be typed in a terminal (UI-RULES G6).
pub fn command_line(ui: &mut egui::Ui, t: &Tokens, command: &str) {
    egui::Frame::new()
        .fill(t.bg.color())
        .stroke(Stroke::new(1.0, t.line.color()))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(command).monospace().color(t.text.color())).wrap(),
            );
        });
}

/// The text an error's "Copy details" button puts on the clipboard: the shared shape of
/// [`raul_ui_model::copy_details`], with this build's version and the system it runs on.
pub fn copy_text(doing: &str, title: &str, detail: &str) -> String {
    let system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    raul_ui_model::copy_details(
        doing,
        title,
        detail,
        &raul_core::build_info::label(),
        &system,
        home().as_deref(),
    )
}

/// The user's home folder; `None` when the system does not say. Copied details write it as `~`, and the real window
/// looks for downloads in it ([`crate::pages::ShellState::home`]).
pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|h| !h.as_os_str().is_empty())
}

/// `line` without the command a tool names at its start (`raul update check: the list could not be read` shows as
/// `the list could not be read`); the copied details keep the whole line.
pub(crate) fn without_command(line: &str) -> &str {
    let mut words = line.split_whitespace();
    if matches!(words.next(), Some("raul" | "nvmod"))
        && let Some((_, rest)) = line.split_once(": ")
    {
        return rest;
    }
    line
}

/// An error anywhere in the window (UI-RULES W3, G4): what was being done, what went wrong, its detail lines as
/// selectable text, and a "Copy details" button that puts the plain, complete text on the clipboard.
///
/// A short error block, a dialog, the status line and a failed job all draw through here, so every one of them can
/// be read with the mouse and the keyboard and copied the same way. `what` is what was being done, `title` what
/// went wrong, and `detail` its lines.
pub fn error_widget(ui: &mut egui::Ui, t: &Tokens, what: &str, title: &str, detail: &str) {
    error_widget_copying(ui, t, what, title, detail, detail);
}

/// [`error_widget`] where the text on the clipboard (`copied`) is not the text on screen (`detail`): for a raw
/// line that is useful in a bug report but means nothing to the player.
pub fn error_widget_copying(
    ui: &mut egui::Ui,
    t: &Tokens,
    what: &str,
    title: &str,
    detail: &str,
    copied: &str,
) {
    crate::blocks::error_card(ui, t, what, title, detail, copied);
}

/// Raul's one short line, only in calm places: the wizard, the Home launch panel and all-clear states (UI-RULES G5).
/// `line` is one of the catalogue's `RAUL_*` strings.
pub fn raul_line(ui: &mut egui::Ui, t: &Tokens, line: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(msg::RAUL.to_uppercase())
                .text_style(theme::section_style())
                .color(t.brand.color())
                .extra_letter_spacing(1.2),
        );
        ui.label(RichText::new(line).color(t.muted.color()));
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_quit_dialog_names_what_it_stops() {
        let one = super::quit_body(&["Stability test".to_owned()]);
        assert!(one.starts_with("Stability test is running."), "{one}");
        assert!(one.contains("stop it?"));
        let two = super::quit_body(&["Benchmark".to_owned(), "The game".to_owned()]);
        assert!(two.starts_with("2 jobs are running."), "{two}");
        assert!(two.contains("stop them?"));
    }

    use super::*;
    use egui_kittest::kittest::Queryable;
    use widgets::Tone;

    /// Every kind of long job, with the page that runs it and what its snackbar's button says.
    const JOB_KINDS: [(View, &str); 6] = [
        (View::Page(PageId::Stability), "Show test"),
        (View::Page(PageId::Benchmarks), "Show benchmark"),
        (View::Page(PageId::SideBySide), "Show pictures"),
        (View::Page(PageId::Lod), "Show LOD"),
        (View::Page(PageId::Collections), "Show collection"),
        (View::Flow(Flow::Ttw), "Show install"),
    ];

    #[test]
    fn every_kind_of_job_has_its_own_icon_and_a_one_row_snackbar_with_show_and_no_cancel() {
        let icons: HashSet<_> = JOB_KINDS.iter().map(|(v, _)| job_look(*v).0).collect();
        assert_eq!(icons.len(), JOB_KINDS.len(), "each kind has its own icon");
        for (view, show) in JOB_KINDS {
            let job = Running {
                label: "A long job",
                view,
                fraction: Some(0.25),
                phase: String::new(),
            };
            let mut go = None;
            let mut h = egui_kittest::Harness::builder()
                .with_size([900.0, 300.0])
                .build_ui(|ui| {
                    crate::set_up(ui.ctx());
                    let t = theme::display(ui.ctx()).tokens();
                    ui.set_width(460.0);
                    job_snackbar(ui, &t, 460.0, &job, &mut go);
                });
            h.run_steps(3);
            assert_eq!(job_look(view).1, show);
            let button = h.get_by_label(show).rect();
            let words = h.get_by_label("A long job · 25 %").rect();
            assert!(h.query_by_label("Cancel").is_none(), "{show}: no Cancel");
            assert!(
                button.height() < 40.0 && words.height() < 32.0,
                "{show}: one row"
            );
            // The icon column: the words start after the 28 point indicator and its gap.
            assert!(words.left() >= 38.0, "{show}: {words:?}");
            assert!(
                button.right() <= 460.0 && words.right() <= button.left(),
                "{show}"
            );
            h.get_by_label(show).click();
            h.run_steps(2);
            drop(h);
            assert_eq!(go, Some(view), "{show}: it goes to the job's page");
        }
    }

    #[test]
    fn nav_rows_stay_in_their_own_height_whatever_their_state_or_badge() {
        // Selected, hovered and focused rows, one with the spinner and a warning badge: no row reaches into the next.
        let rects = std::cell::RefCell::new(Vec::new());
        let mut h = egui_kittest::Harness::new_ui(|ui| {
            crate::set_up(ui.ctx());
            let t = theme::display(ui.ctx()).tokens();
            ui.set_width(250.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut all = rects.borrow_mut();
            all.clear();
            let states = [
                (PageId::Home, false, None, false),
                (
                    PageId::Stability,
                    true,
                    Some(NavBadge::Count(Tone::Warn, 1)),
                    true,
                ),
                (PageId::Versions, false, Some(NavBadge::Update), true),
                (PageId::Mods, false, None, false),
            ];
            for (page, current, badge, working) in states {
                let r = nav_entry(ui, &t, "Item", page, current, (badge, working), true);
                all.push(r.rect);
            }
        });
        h.run_steps(3);
        for state in 0..3 {
            if state == 1 {
                h.get_all_by_label("Item").nth(2).unwrap().hover();
            } else if state == 2 {
                h.get_all_by_label("Item").nth(1).unwrap().focus();
            }
            h.run_steps(3);
            let rects = rects.borrow();
            for pair in rects.windows(2) {
                assert!(pair[0].bottom() <= pair[1].top() + 0.5, "{pair:?}");
            }
            for r in rects.iter() {
                assert!((r.height() - NAV_HEIGHT).abs() < 0.5, "{r:?}");
            }
        }
    }

    #[test]
    fn a_fixture_keeps_its_untested_setup_and_its_active_profile() {
        let page = pages::registry()
            .into_iter()
            .find(|p| p.view() == View::Page(PageId::LoadOrder))
            .unwrap();
        let fixture = pages::Fixture {
            name: "x",
            page,
            shell: ShellState {
                untested: Untested::Shown,
                active_profile: "Hardcore".to_owned(),
                ..ShellState::default()
            },
        };
        let mut app = App::fixture(
            fixture,
            Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]),
        );
        let ctx = egui::Context::default();
        app.route_stability(&ctx);
        assert_eq!(app.shell.untested, Untested::Shown);
        assert_eq!(app.profiles().active().name, "Hardcore");
        app.shell.untested = Untested::Dismissed;
        app.route_stability(&ctx);
        assert_eq!(app.shell.untested, Untested::Hidden);
    }

    struct NoExec;

    impl raul_ui_service::Exec for NoExec {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Err("not asked".to_owned())
        }
    }

    /// A command that prints nothing and does not end until the test drops the sender.
    struct Silent(std::sync::Mutex<std::sync::mpsc::Receiver<()>>);

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            let _ = self.0.lock().unwrap().recv();
            Err("released".to_owned())
        }
    }

    #[test]
    fn the_footer_names_a_lod_build_that_has_not_reported_yet() {
        let (release, held) = std::sync::mpsc::channel();
        let exec = std::sync::Arc::new(Silent(std::sync::Mutex::new(held)));
        let mut app = App::new(Jobs::new(exec).scripted(&[]));
        let id = app
            .jobs
            .start(
                raul_ui_service::registry::Action::Lod,
                vec!["generate".to_owned()],
                true,
            )
            .unwrap();
        app.shell.lod_job = Some(id);
        app.jobs.poll();
        assert!(app.jobs.table().get(id).is_none(), "nothing reported yet");
        assert_eq!(app.live_status().as_deref(), Some("Building LOD…"));
        drop(release);
        assert!(app.jobs.wait_all(std::time::Duration::from_secs(30)));
        assert_eq!(app.live_status(), None, "a build that ended is not named");
    }

    #[test]
    fn a_quiet_follow_up_leaves_the_footer_to_the_action_it_follows() {
        let (began, started) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let job = raul_ui_service::DirectJob::reading(move |_, _| {
            let _ = began.send(());
            let _ = held.recv();
            Ok(nvmod_api::Outcome::Done(serde_json::Value::Null))
        });
        let mut app = App::new(Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]));
        let id = app
            .jobs
            .start_direct(raul_ui_service::registry::Action::Scene, job, false)
            .unwrap();
        app.jobs.quieten(id);
        // The job reports that it started before it blocks, so it is really in the table while it runs.
        started
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("the quiet job started");
        app.jobs.poll();
        assert!(app.jobs.table().get(id).is_some(), "the quiet job runs");
        assert_eq!(
            app.live_status(),
            None,
            "the footer keeps the status of the action the job follows"
        );
        drop(release);
        assert!(app.jobs.wait_all(std::time::Duration::from_secs(30)));
    }

    fn warn(count: u32) -> Attention {
        Attention {
            severity: Severity::Warning,
            count,
        }
    }

    #[test]
    fn the_versions_badge_is_a_warning_with_the_number_of_unsaved_changes() {
        let with = NavFacts {
            unsaved_changes: 3,
            ..NavFacts::default()
        };
        assert_eq!(
            nav_badge(PageId::ProfileVersions, None, &with),
            Some(NavBadge::Count(widgets::Tone::Warn, 3))
        );
        assert_eq!(
            nav_badge(PageId::ProfileVersions, None, &NavFacts::default()),
            None
        );
        assert_eq!(nav_badge(PageId::Stability, None, &with), None);
    }

    #[test]
    fn the_shell_reads_the_unsaved_changes_into_the_facts() {
        let mut app = App::new(Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]));
        assert_eq!(app.facts().unsaved_changes, 0);
        app.shell.unsaved = Some(crate::changes::sample());
        assert!(app.facts().unsaved_changes > 0);
        app.shell.unsaved.as_mut().expect("set").discard();
        assert_eq!(app.facts().unsaved_changes, 0);
    }

    #[test]
    fn the_load_order_badge_prefers_what_the_page_reports() {
        let facts = NavFacts {
            order_errors: Some(4),
            ..NavFacts::default()
        };
        assert_eq!(
            nav_badge(PageId::LoadOrder, Some(&warn(2)), &facts),
            Some(NavBadge::Count(Tone::Warn, 2))
        );
    }

    #[test]
    fn the_load_order_badge_falls_back_to_home_and_never_shows_zero() {
        let none = NavFacts::default();
        assert_eq!(
            nav_badge(
                PageId::LoadOrder,
                None,
                &NavFacts {
                    order_errors: Some(3),
                    ..NavFacts::default()
                }
            ),
            Some(NavBadge::Count(Tone::Warn, 3))
        );
        let clean = NavFacts {
            order_errors: Some(0),
            ..NavFacts::default()
        };
        assert_eq!(nav_badge(PageId::LoadOrder, None, &clean), None);
        assert_eq!(nav_badge(PageId::LoadOrder, None, &none), None);
        assert_eq!(nav_badge(PageId::Lod, Some(&warn(0)), &none), None);
    }

    #[test]
    fn home_and_installed_show_no_badge_whatever_they_report() {
        let facts = NavFacts {
            order_errors: Some(2),
            update_available: true,
            ..NavFacts::default()
        };
        assert_eq!(nav_badge(PageId::Home, Some(&warn(2)), &facts), None);
        assert_eq!(nav_badge(PageId::Mods, Some(&warn(2)), &facts), None);
    }

    #[test]
    fn the_system_badge_is_the_update_dot_only_when_an_update_is_known() {
        let known = NavFacts {
            update_available: true,
            ..NavFacts::default()
        };
        assert_eq!(
            nav_badge(PageId::Versions, None, &known),
            Some(NavBadge::Update)
        );
        assert_eq!(
            nav_badge(PageId::Versions, None, &NavFacts::default()),
            None
        );
        assert_eq!(nav_badge(PageId::Mods, None, &known), None);
    }

    #[test]
    fn the_pill_shows_for_the_setup_pages_once_a_mod_is_on() {
        let on = NavFacts {
            enabled_mods: Some(3),
            ..NavFacts::default()
        };
        let off = NavFacts {
            enabled_mods: Some(0),
            ..NavFacts::default()
        };
        let want = Some((Tone::Warn, msg::NOT_TESTED_YET));
        assert_eq!(header_pill(View::Page(PageId::Mods), &on), want);
        assert_eq!(header_pill(View::Page(PageId::LoadOrder), &on), want);
        assert_eq!(header_pill(View::Page(PageId::Stability), &on), want);
        assert_eq!(header_pill(View::Page(PageId::Lod), &on), None);
        assert_eq!(header_pill(View::Page(PageId::Mods), &off), None);
        assert_eq!(
            header_pill(View::Page(PageId::Mods), &NavFacts::default()),
            None
        );
        let stable = NavFacts {
            known_stable: Some(true),
            ..on
        };
        let want = Some((Tone::Ok, msg::TESTED_STABLE));
        assert_eq!(header_pill(View::Page(PageId::Mods), &stable), want);
        let untested = NavFacts {
            known_stable: Some(false),
            ..stable
        };
        assert_eq!(
            header_pill(View::Page(PageId::Mods), &untested),
            Some((Tone::Warn, msg::NOT_TESTED_YET))
        );
    }

    #[test]
    fn a_session_starts_with_the_one_default_profile() {
        let p = default_profiles();
        assert_eq!(p.active().name, msg::DEFAULT_PROFILE);
        assert_eq!(p.list().len(), 1);
    }

    /// Refuses every command with the reason it prints: a `raul` that will not do what it was asked.
    struct Refusing;

    impl raul_ui_service::Exec for Refusing {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Ok(raul_ui_service::Output {
                code: Some(1),
                stdout: "{}".to_owned(),
                stderr: "a version with that name exists\n".to_owned(),
            })
        }
    }

    /// Refuses `raul config get instance` the first `left` times, then names `/synthetic/instance`.
    #[derive(Default)]
    struct Flaky {
        left: std::sync::Mutex<u32>,
        calls: std::sync::Mutex<u32>,
    }

    impl Flaky {
        fn calls(&self) -> u32 {
            *self.calls.lock().expect("the flaky lookup is not poisoned")
        }
    }

    impl raul_ui_service::Exec for Flaky {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            *self.calls.lock().expect("the flaky lookup is not poisoned") += 1;
            let mut left = self.left.lock().expect("the flaky lookup is not poisoned");
            if *left > 0 {
                *left -= 1;
                return Ok(raul_ui_service::Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "the configuration file could not be read\n".to_owned(),
                });
            }
            Ok(raul_ui_service::Output {
                code: Some(0),
                stdout: r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{"key":"instance","value":"/synthetic/instance","read_only":true}],"error":null}"#
                    .to_owned(),
                stderr: String::new(),
            })
        }
    }

    /// The changes dialog of a real Profile, with `name` asked for as a new version: what the shell is left with.
    fn asked_to_create(name: &str) -> crate::changes::Unsaved {
        let mut unsaved = crate::changes::sample();
        // The Profile's own versions are read from `raul versions`, so the dialog asks the shell for the change.
        unsaved.real = true;
        create_in_dialog(unsaved, name)
    }

    /// `unsaved` after `name` was typed in its dialog and Create pressed.
    fn create_in_dialog(mut unsaved: Unsaved, name: &str) -> Unsaved {
        use std::cell::RefCell;
        use std::rc::Rc;
        unsaved.open_name(name);
        let kept = Rc::new(RefCell::new(unsaved));
        let drawn = Rc::clone(&kept);
        let mut h = egui_kittest::Harness::builder()
            .with_size([700.0, 500.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                crate::changes::dialog(
                    ui.ctx(),
                    &crate::theme::DARK,
                    Some(&mut drawn.borrow_mut()),
                );
            });
        h.run();
        h.get_by_label(crate::changes::CREATE).click();
        h.run_steps(2);
        let asked = kept.borrow().clone();
        assert!(asked.has_requests(), "the dialog asked for the version");
        asked
    }

    /// Which fixtures keep asking for another frame once their first frames are drawn.
    fn repainting_fixtures() -> Vec<String> {
        let mut names = Vec::new();
        for fixture in pages::fixtures() {
            let name = fixture.name.to_string();
            let app = App::fixture(
                fixture,
                Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]),
            );
            let mut h = egui_kittest::Harness::builder()
                .with_size([1280.0, 800.0])
                .with_accessibility_check(false)
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    app
                });
            h.run_steps(3);
            // A job a page starts on its own answers from another thread, and the frame that takes the answer is
            // not a repaint nobody asked for: let those answers in (a slow runner is later with them than a quick
            // one) before judging whether the window rests.
            std::thread::sleep(std::time::Duration::from_millis(300));
            h.run_steps(3);
            if h.try_run().is_err() {
                names.push(name);
            }
        }
        names
    }

    /// What the page body's scroll area measured for `fixture` once its first frames are drawn.
    fn page_scroll_of(fixture: pages::Fixture, size: [f32; 2]) -> Option<PageScroll> {
        let app = App::fixture(
            fixture,
            Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size(size)
            .with_accessibility_check(false)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(6);
        h.ctx
            .data(|d| d.get_temp::<PageScroll>(egui::Id::unique(PAGE_SCROLL_PROBE)))
    }

    #[test]
    fn a_page_scrolls_to_its_last_block_plus_the_page_end_room_and_no_further() {
        // Every fixture, the long lists (`large-list`) and the short pages alike.
        let mut off = Vec::new();
        let mut seen = 0;
        for fixture in pages::fixtures() {
            let name = fixture.name.to_string();
            let Some(s) = page_scroll_of(fixture, [1280.0, 800.0]) else {
                continue;
            };
            seen += 1;
            let used = s.drawn_bottom - s.content_top;
            let bar = crate::layout::ABAR_BOTTOM + crate::layout::ABAR_HEIGHT;
            if used <= s.viewport_height - bar {
                // What ends above the action bar does not scroll.
                if s.content_height > s.viewport_height + 0.5 {
                    off.push(format!("{name}: fits ({used}) but is {}", s.content_height));
                }
            } else {
                // What does not fit scrolls to its last block plus the room after it, and no further.
                let expected = used + CONTENT_BOTTOM;
                if (s.content_height - expected).abs() > 0.5 {
                    off.push(format!("{name}: {} vs {expected}", s.content_height));
                }
            }
        }
        assert!(seen > 100, "the fixtures were measured: {seen}");
        assert!(off.is_empty(), "scrolls past its end: {off:?}");
    }

    #[test]
    fn home_fits_a_window_of_the_owners_size_with_and_without_a_notice_and_does_not_scroll() {
        let mut checked = 0;
        for fixture in pages::fixtures() {
            let name = fixture.name.to_string();
            if !["ready", "untested"].contains(&name.as_str()) {
                continue;
            }
            let Some(s) = page_scroll_of(fixture, [1040.0, 763.0]) else {
                continue;
            };
            let used = s.drawn_bottom - s.content_top;
            if used <= s.viewport_height - (crate::layout::ABAR_BOTTOM + crate::layout::ABAR_HEIGHT)
            {
                checked += 1;
                assert!(
                    s.content_height <= s.viewport_height + 0.5,
                    "{name}: content {} in a view of {}",
                    s.content_height,
                    s.viewport_height
                );
            }
        }
        assert!(checked > 0, "a Home page that fits was measured");
    }

    #[test]
    fn an_idle_window_does_not_repaint_continuously() {
        // An idle frame asks for no frame right after it, so a window nobody touches costs nothing, and a scroll
        // gets the frame time that is not spent repainting. Only the states that show work in progress (a spinner,
        // a bar, a countdown) may keep asking.
        const ANIMATED: &[&str] = &[
            "checking",
            "running",
            "install-installing",
            "loading",
            "waiting-for-file",
            "installing",
            "sorting",
            "applying",
            "generating",
            "generating-objects",
            "update-checking",
            "update-installing",
            "update-downloading",
            "engine-updating",
            "demo-running",
            "saving",
            "reading",
            "game-looking",
            "engine-working",
            "file-search",
            "installing-no-estimate",
            "cancelling",
            "run-in-progress",
        ];
        let busy: Vec<String> = repainting_fixtures()
            .into_iter()
            .filter(|n| !ANIMATED.contains(&n.as_str()))
            .collect();
        assert!(busy.is_empty(), "these idle fixtures repaint: {busy:?}");
    }

    #[test]
    fn a_change_asked_for_with_no_instance_says_so_and_keeps_the_dialog() {
        let mut app = App::new(Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]));
        assert!(app.shell.instance.is_none());
        app.shell.unsaved = Some(asked_to_create("Without flora"));
        app.run_changes_requests();
        let unsaved = app.shell.unsaved.as_ref().expect("the dialog stays");
        assert!(
            unsaved.dialog_open(),
            "the dialog comes back for another try"
        );
        assert!(
            !unsaved.has_requests(),
            "nothing waits for a change that cannot run"
        );
        assert!(
            app.shell
                .toasts
                .visible()
                .iter()
                .any(|toast| toast.text == CHANGES_NO_INSTANCE),
            "the person is told why nothing happened"
        );
        assert_eq!(
            name_shown(unsaved.clone()).as_deref(),
            Some("Without flora"),
            "the typed name is still in its field"
        );
    }

    /// What the name field of the dialog of `unsaved` holds; `None` when the dialog shows no such field.
    fn name_shown(mut unsaved: Unsaved) -> Option<String> {
        use eframe::egui::accesskit::Role;
        use egui_kittest::kittest::NodeT;
        let mut h = egui_kittest::Harness::builder()
            .with_size([700.0, 500.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                crate::changes::dialog(ui.ctx(), &crate::theme::DARK, Some(&mut unsaved));
            });
        h.run();
        h.query_by_role_and_label(Role::TextInput, crate::changes::NAME_LABEL)
            .and_then(|field| field.accesskit_node().value())
    }

    #[test]
    fn every_refused_change_is_said_and_a_typed_name_is_kept() {
        let mut app =
            App::new(Jobs::new(std::sync::Arc::new(Refusing)).scripted(&["versions-save"]));
        app.shell.instance = Some("/synthetic/instance".to_owned());
        // Three versions asked for at once: the first takes the writer's place, so the other two are refused.
        let thrice = create_in_dialog(
            create_in_dialog(asked_to_create("First"), "Second"),
            "Third",
        );
        app.shell.unsaved = Some(thrice);
        app.run_changes_requests();
        let said = app
            .shell
            .toasts
            .visible()
            .iter()
            .filter(|toast| toast.text == msg::JOB_BUSY.what)
            .count();
        assert_eq!(said, 2, "each refused change is said");
        let unsaved = app.shell.unsaved.clone().expect("the dialog comes back");
        assert_eq!(name_shown(unsaved).as_deref(), Some("Second"));
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
    }

    #[test]
    fn a_change_that_does_not_go_through_says_why() {
        let mut app =
            App::new(Jobs::new(std::sync::Arc::new(Refusing)).scripted(&["versions-save"]));
        app.shell.instance = Some("/synthetic/instance".to_owned());
        app.shell.unsaved = Some(asked_to_create("Without flora"));
        app.run_changes_requests();
        assert!(
            app.shell.unsaved.is_none(),
            "the dialog closes as the change starts"
        );
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
        app.track_changes();
        assert!(
            app.shell
                .toasts
                .visible()
                .iter()
                .any(|toast| toast.text.contains("a version with that name exists")),
            "the command's own reason is said: {:?}",
            app.shell
                .toasts
                .visible()
                .iter()
                .map(|toast| toast.text.clone())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_change_that_started_is_tracked_when_the_next_one_is_refused() {
        let mut app =
            App::new(Jobs::new(std::sync::Arc::new(Refusing)).scripted(&["versions-save"]));
        app.shell.instance = Some("/synthetic/instance".to_owned());
        // Two versions asked for at once: the first takes the writer's place, so the second is refused.
        let twice = create_in_dialog(asked_to_create("First"), "Second");
        app.shell.unsaved = Some(twice);
        app.run_changes_requests();
        assert_eq!(app.changes.len(), 1, "the command that started is kept");
        assert_eq!(app.changes[0].request, Request::Create("First".to_owned()));
        assert!(
            app.shell.unsaved.as_ref().is_some_and(Unsaved::dialog_open),
            "the dialog comes back for the refused one"
        );
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
        app.track_changes();
        assert!(app.changes.is_empty(), "the first one finished");
        assert!(
            app.shell
                .toasts
                .visible()
                .iter()
                .any(|toast| toast.text.contains("a version with that name exists")),
            "and how it ended is said"
        );
    }

    /// [`Refusing`], keeping what it was asked.
    #[derive(Default)]
    struct RecordedRefusal(std::sync::Mutex<Vec<Vec<String>>>);

    impl raul_ui_service::Exec for RecordedRefusal {
        fn run(&self, args: &[String]) -> Result<raul_ui_service::Output, String> {
            self.0
                .lock()
                .expect("the record is not poisoned")
                .push(args.to_vec());
            raul_ui_service::Exec::run(&Refusing, args)
        }
    }

    #[test]
    fn a_refused_create_reopens_the_dialog_with_the_name_and_says_why() {
        use eframe::egui::accesskit::Role;
        use egui_kittest::kittest::NodeT;
        let exec = std::sync::Arc::new(RecordedRefusal::default());
        // A page that is still loading starts nothing of its own, and a fixture looks nothing up behind the shell.
        let fixture = pages::fixtures()
            .into_iter()
            .find(|f| f.name == "loading" && f.page.view() == View::Page(PageId::LoadOrder))
            .expect("the Load order page has a loading fixture");
        let mut app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&["versions-save"]),
        );
        app.shell.instance = Some("/synthetic/instance".to_owned());
        let mut unsaved = crate::changes::sample();
        unsaved.real = true;
        unsaved.open_name("Bad/name");
        app.shell.unsaved = Some(unsaved);
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label(crate::changes::CREATE).click();
        h.run_steps(4);
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(10))
        );
        h.run_steps(4);
        let calls = exec.0.lock().expect("the record is not poisoned").clone();
        let save = calls
            .iter()
            .find(|c| c.starts_with(&["versions".to_owned(), "save".to_owned()]))
            .expect("the version was asked for");
        assert_eq!(
            save[..5],
            [
                "versions",
                "save",
                "Bad/name",
                "--instance",
                "/synthetic/instance"
            ]
        );
        assert!(
            h.query_by_label_contains("a version with that name exists")
                .is_some(),
            "the command's own reason is shown"
        );
        let field = h.get_by_role_and_label(Role::TextInput, crate::changes::NAME_LABEL);
        assert_eq!(
            field.accesskit_node().value().as_deref(),
            Some("Bad/name"),
            "the dialog is back with what was typed"
        );
    }

    #[test]
    fn a_palette_action_the_page_cannot_run_yet_says_so() {
        let fixture = pages::fixtures()
            .into_iter()
            .find(|f| f.name == "loading" && f.page.view() == View::Page(PageId::LoadOrder))
            .expect("the Load order page has a loading fixture");
        let mut app = App::fixture(
            fixture,
            Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]),
        );
        app.shell.task = Some(Task::SortLoadOrder);
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(2);
        assert!(
            h.state_mut().shell_mut().task.is_some(),
            "the task waits for the page that is still reading"
        );
        h.run_steps(TASK_WAIT_FRAMES as usize + 2);
        assert!(h.state_mut().shell_mut().task.is_none());
        assert!(
            h.query_by_label(TASK_NOT_NOW).is_some(),
            "the person is told the action did not run"
        );
    }

    #[test]
    fn a_profile_whose_setup_passed_its_test_carries_no_not_tested_note() {
        let setup = raul_core::stability::Setup {
            mods: vec![("Wasteland Flora Overhaul".to_owned(), true)],
            plugins: vec!["FalloutNV.esm".to_owned()],
            ttw: false,
        };
        let mut record = raul_core::stability::Stability::default();
        record.record_pass(
            raul_core::stability::signature(&setup),
            "80 cells, 20 min".to_owned(),
            10,
        );
        let mut app = App::new(Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]));
        let note = |app: &App| {
            app.menu_items(false)
                .into_iter()
                .find(|item| item.checked)
                .and_then(|item| item.note)
        };
        assert_eq!(note(&app), Some(msg::NOT_TESTED_NOTE), "no record yet");
        app.shell.stability = Some(record);
        app.shell.mod_setup = Some(setup.clone());
        assert_eq!(note(&app), None, "the record says this setup passed");
        // A mod switched on since: the setup is not the one that passed.
        app.shell.mod_setup = Some(raul_core::stability::Setup {
            mods: vec![
                ("Wasteland Flora Overhaul".to_owned(), true),
                ("Tougher Traders".to_owned(), true),
            ],
            ..setup
        });
        assert_eq!(note(&app), Some(msg::NOT_TESTED_NOTE));
    }

    #[test]
    fn a_profile_that_is_not_active_is_noted_from_its_own_record() {
        let mut app = App::new(Jobs::new(std::sync::Arc::new(NoExec)).scripted(&[]));
        let first = app.profiles.active().clone();
        assert!(
            app.profiles
                .create("Hardcore", "hardcore".to_owned())
                .is_ok()
        );
        let note = |app: &App| {
            app.menu_items(false)
                .into_iter()
                .find(|item| item.label == first.name)
                .and_then(|item| item.note)
        };
        assert_eq!(note(&app), Some(msg::NOT_TESTED_NOTE), "no record yet");
        // The active Profile's record says nothing about the one that is not active.
        let mut record = raul_core::stability::Stability::default();
        record.record_pass("synthetic".to_owned(), "80 cells, 20 min".to_owned(), 10);
        app.shell.stability = Some(record.clone());
        assert_eq!(note(&app), Some(msg::NOT_TESTED_NOTE));
        app.per_profile
            .entry(first.id.clone())
            .or_default()
            .stability = record;
        assert_eq!(note(&app), None, "its own record holds a passing test");
    }

    #[test]
    fn the_footer_counts_the_jobs_beside_the_lod_build() {
        use raul_ui_model::job::{JobEvent, JobTable};
        let mut table = JobTable::default();
        for (id, op) in [(1, "lod"), (2, "sort"), (3, "versions")] {
            table.apply(JobEvent::Started {
                id: JobId(id),
                op: op.to_owned(),
                writes: false,
                cancellable: false,
            });
            let line = footer_line(table.jobs(), Some(JobId(1)));
            let want = match id {
                1 => "Building LOD…",
                2 => "Building LOD… · 1 more",
                _ => "Building LOD… · 2 more",
            };
            assert_eq!(line.as_deref(), Some(want));
        }
        assert_eq!(
            footer_line(table.jobs(), None).as_deref(),
            Some("Working… · 2 more"),
            "without a LOD build the others are counted once"
        );
    }

    #[test]
    fn the_footer_names_the_job_that_runs_and_counts_the_others() {
        use raul_ui_model::job::{JobEvent, JobTable, Outcome};
        let mut table = JobTable::default();
        let started = |id: u64, op: &str| JobEvent::Started {
            id: JobId(id),
            op: op.to_owned(),
            writes: false,
            cancellable: false,
        };
        let progress = |id: u64, phase: &str, done: u64, total: u64| JobEvent::Progress {
            id: JobId(id),
            seq: 1,
            phase: phase.to_owned(),
            done,
            total: Some(total),
            message: None,
            minutes_left: None,
        };
        assert_eq!(jobs_line(&[], None), None, "nothing runs, nothing to say");
        table.apply(started(1, "sort"));
        table.apply(progress(1, "Sorting", 21, 50));
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Sorting · 42 %")
        );
        // A job with no estimate of its own keeps its words, and the ones beside it are counted.
        table.apply(started(2, "versions"));
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Working… · 1 more")
        );
        // The LOD build keeps its own words and the share its page shows.
        table.apply(started(3, "lod"));
        table.apply(progress(3, "Terrain", 1, 4));
        assert_eq!(
            jobs_line(table.jobs(), Some(JobId(3))).as_deref(),
            Some("Building LOD · 25 %")
        );
        table.apply(JobEvent::Finished {
            id: JobId(3),
            seq: 2,
            outcome: Outcome::Completed,
            exit: raul_ui_model::ExitClass::Ok,
        });
        table.apply(JobEvent::Finished {
            id: JobId(2),
            seq: 2,
            outcome: Outcome::Completed,
            exit: raul_ui_model::ExitClass::Ok,
        });
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Sorting · 42 %"),
            "only the sort still runs"
        );
    }

    /// Ends well and names nothing.
    struct Empty;

    impl raul_ui_service::Exec for Empty {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Ok(raul_ui_service::Output {
                code: Some(0),
                stdout: "{}".to_owned(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn a_lookup_that_ends_well_but_names_nothing_raises_no_toast() {
        let mut app = App::new(Jobs::new(std::sync::Arc::new(Empty)).scripted(&["config-get"]));
        app.track_instance();
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
        app.track_instance();
        assert!(app.shell.instance.is_none());
        assert!(app.shell.toasts.visible().is_empty());
    }

    #[test]
    fn an_instance_lookup_that_fails_is_said_and_tried_again() {
        let exec = std::sync::Arc::new(Flaky {
            left: std::sync::Mutex::new(1),
            calls: std::sync::Mutex::new(0),
        });
        let mut app = App::new(Jobs::new(exec.clone()).scripted(&["config-get"]));
        app.shell.now = 0.0;
        app.track_instance();
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
        app.track_instance();
        assert!(
            app.shell.instance.is_none(),
            "one bad answer names no Instance"
        );
        assert!(
            app.shell
                .toasts
                .visible()
                .iter()
                .any(|toast| toast.text.contains("could not be read")),
            "it says why"
        );
        assert_eq!(exec.calls(), 1, "the first look");
        // The next look waits a moment, so a broken configuration is not asked on every frame.
        app.shell.now = 1.0;
        app.track_instance();
        assert_eq!(exec.calls(), 1, "no look before the wait is over");
        app.shell.now = 2.0;
        app.track_instance();
        assert!(app.wait_for_jobs(std::time::Duration::from_secs(10)));
        app.track_instance();
        assert_eq!(app.shell.instance.as_deref(), Some("/synthetic/instance"));
        assert_eq!(exec.calls(), 2, "the look that worked");
    }
}
