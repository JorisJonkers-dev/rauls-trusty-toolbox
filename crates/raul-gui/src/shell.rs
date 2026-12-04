// SPDX-License-Identifier: GPL-3.0-only
//! The app shell of `docs/design/mockup.html` (UI-RULES P1, A1, A2, G1 to G6): the top bar with the setup strip
//! and Play, the sidebar of two groups, the page header, the footer status line, routing by number keys, and the
//! dialog layer. Below 860 px the sidebar becomes a wrapping bar under the top bar.
//!
//! It also holds the one error widget every error surface draws through ([`error_widget`]): selectable text and a
//! "Copy details" button whose text [`copy_text`] builds.

use crate::catalogue as msg;
use crate::dialog::{Answer, Dialog, Dialogs, NameField};
use crate::icons::{self, Icon};
use crate::jobs::Jobs;
use crate::overlays::Overlays;
use crate::pages::{self, NavFacts, Page, PageCx, SetupOffer, ShellState, Task, Untested};
use crate::store::{AppState, DEFAULT_PROFILE, ProfileData, Store};
use crate::theme::{self, Tokens};
use crate::widgets;
use eframe::egui::{self, Color32, RichText, Stroke};
use raul_ui_model::dialog::Named;
use raul_ui_model::job::{JobId, JobState};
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

const PROFILE_NEW: &str = "profile-new";
const PROFILE_DUPLICATE: &str = "profile-duplicate";
const PROFILE_RENAME: &str = "profile-rename";
const PROFILE_DELETE: &str = "profile-delete";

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
}

/// How the shell keeps [`ShellState::instance`] current: one `raul config get instance` at start, and another after
/// each `raul config set` or `unset` job ends.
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
    /// A configuration change ended while a lookup ran: look again once it ends.
    again: bool,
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
        self.shell.picker.begin_frame();
        self.overlay_keys(&ctx);
        self.jobs.poll();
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
            if let Some(found) = self
                .jobs
                .output(id)
                .filter(|o| o.code == Some(0))
                .and_then(|o| instance_of(&o.stdout))
            {
                self.shell.instance = found;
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
        if lookup.job.is_none() && (first || lookup.again) {
            lookup.asked = true;
            lookup.again = false;
            if let Some(cmd) = raul_ui_service::registry::command("config-get") {
                lookup.job = self
                    .jobs
                    .start(cmd.action, cmd.args(["instance".to_owned()]), cmd.writes)
                    .ok();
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
                self.shell.unsaved = crate::pages::profile_versions::bar_of(&listed);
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

    /// Starts the `raul versions` commands the changes dialog asked for. The bar goes away as they start, and the
    /// Versions page reads the Profile again when it is shown, which brings the bar back if changes remain.
    fn run_changes_requests(&mut self) {
        let Some(unsaved) = self.shell.unsaved.as_mut() else {
            return;
        };
        let requests = unsaved.take_requests();
        if requests.is_empty() {
            return;
        }
        let Some(instance) = self.shell.instance.clone() else {
            return;
        };
        for request in requests {
            let command = match request {
                crate::changes::Request::Discard => discard_command(&instance),
                crate::changes::Request::SaveCurrent => update_command(&instance),
                crate::changes::Request::Create(name) => save_command(&instance, &name),
            };
            if let Err(said) = crate::pages::settings::start_job(
                &mut self.jobs,
                &self.shell.active_profile,
                &command,
                None,
            ) {
                self.shell.toast(said.what.to_owned());
            }
        }
        self.shell.unsaved = None;
        self.shell.versions_due = true;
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
            if let Some(since) = self.shell.playing_since {
                // The demo's Stop with the minutes played, from the time Home started the game.
                let label = format!(
                    "{} · {}",
                    msg::STOP,
                    raul_core::playtime::duration_text(since.elapsed().as_secs())
                );
                if widgets::button_icon(ui, widgets::ButtonKind::Ghost, Some(Icon::Stop), &label)
                    .clicked()
                {
                    self.shell.stop_requested = true;
                }
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs(1));
            } else if self.shell.starting_game {
                // `raul run` is on its way: Play would do nothing, so it says it is starting and cannot be pressed
                // (UI-RULES G3: a press is never a silent no-op).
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
            } else {
                let mut play = widgets::button_icon(
                    ui,
                    widgets::ButtonKind::Primary,
                    Some(Icon::Play),
                    msg::PLAY,
                );
                if let Some(why) = blocked {
                    play = play.on_hover_text(why.what);
                }
                if play.clicked() {
                    self.play(blocked);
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

    /// What the pages know for the sidebar badges and header pills, merged: the first page that has read a fact wins.
    fn facts(&self) -> NavFacts {
        self.pages
            .iter()
            .map(|p| p.nav_facts())
            .fold(NavFacts::default(), |all, f| NavFacts {
                order_errors: all.order_errors.or(f.order_errors),
                update_available: all.update_available || f.update_available,
                enabled_mods: all.enabled_mods.or(f.enabled_mods),
                known_stable: all.known_stable.or(f.known_stable),
            })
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
        // No profile has a recorded stability test yet, so every one is not tested.
        let items = self.profiles.menu(busy, |_| true);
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
        if !items.is_empty() {
            egui::Area::new(egui::Id::unique("toasts"))
                .order(egui::Order::Tooltip)
                .anchor(
                    egui::Align2::CENTER_BOTTOM,
                    egui::vec2(0.0, -(FOOT_HEIGHT + 8.0)),
                )
                .show(ctx, |ui| {
                    ui.set_width(440.0_f32.min(ctx.content_rect().width() - 32.0));
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for (id, text, undo) in &items {
                        egui::Frame::new()
                            .fill(t.sel.color())
                            .corner_radius(14)
                            .inner_margin(egui::Margin {
                                left: 16,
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
                            .show(ui, |ui| {
                                ui.set_min_height(36.0);
                                ui.set_width(ui.available_width());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add(
                                                egui::Button::new("×")
                                                    .frame(false)
                                                    .min_size(egui::vec2(32.0, 32.0)),
                                            )
                                            .on_hover_text("Dismiss")
                                            .clicked()
                                        {
                                            dismissed = Some(*id);
                                        }
                                        if undo.is_some()
                                            && widgets::small_button(
                                                ui,
                                                widgets::ButtonKind::Ghost,
                                                "Undo",
                                            )
                                            .clicked()
                                        {
                                            undone = Some(*id);
                                        }
                                        ui.with_layout(
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(egui::Label::new(text).wrap());
                                            },
                                        );
                                    },
                                );
                            });
                    }
                });
        }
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
                    if nav_entry(ui, &t, title, page, app.view == view, badge, !narrow).clicked() {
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
        let profile = self.profiles.active().name.clone();
        self.shell.active_profile.clone_from(&profile);
        self.shell.profile_names = self
            .profiles
            .list()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        self.apply_wizard_name(&profile);
        let Some(page) = self.pages.iter_mut().find(|p| p.view() == view) else {
            return;
        };
        let mut cx = PageCx {
            tokens: &t,
            shell: &mut self.shell,
            dialogs: &mut self.dialogs,
            jobs: &mut self.jobs,
            repaint: Some(ui.ctx().clone()),
        };
        if let Some(task) = cx.shell.task.take() {
            page.palette_task(&task, &mut cx);
        }
        let full = ui.max_rect();
        // The wizard's column is centred, at most `WIZARD_WIDTH` wide (the demo's `.wiz .inner`).
        let gutter = if view == View::Flow(Flow::Setup) {
            ((full.width() - WIZARD_WIDTH) / 2.0).max(CONTENT_SIDE)
        } else {
            CONTENT_SIDE
        };
        let side = egui::vec2(gutter, 0.0);
        // The header (product rule 7): title and one status phrase; the page's buttons are in the action bar.
        let mut shown_line = String::new();
        let mut chip = None;
        let header =
            egui::Rect::from_min_max(full.min + egui::vec2(gutter, CONTENT_TOP), full.max - side);
        let used = ui
            .scope_builder(egui::UiBuilder::new().max_rect(header), |ui| {
                // The gap below the header is exactly `HEADER_GAP`: no item spacing is added to it.
                ui.spacing_mut().item_spacing.y = 0.0;
                shown_line = page.state_line();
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
                            sub: &shown_line,
                            status: page.state_tone(),
                            pill: header_pill(view, &facts),
                            profile: None,
                        },
                    );
                }
                ui.add_space(if view == View::Flow(Flow::Setup) {
                    crate::layout::WIZARD_MARGIN_TOP - CONTENT_TOP
                } else {
                    crate::layout::HEADER_GAP
                });
                page.pinned(ui, &mut cx);
            })
            .response
            .rect;
        let body = egui::Rect::from_min_max(egui::pos2(full.left(), used.bottom()), full.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let inner = ui.max_rect().shrink2(side);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                        page.ui(ui, &mut cx);
                    });
                    ui.add_space(CONTENT_BOTTOM);
                });
        });
        let action = widgets::action_bar(ui, full, &t, |ui| page.tools(ui, &mut cx));
        crate::changes::bar(ui, full, &t, action, cx.shell.unsaved.as_mut(), view);

        // The header is drawn before the page, so a state the page changed while drawing shows in the next frame:
        // ask for it, or the line under the title keeps the old state until the person moves the mouse.
        if page.state_line() != shown_line {
            ui.ctx().request_repaint();
        }
        if let Some(chip) = chip {
            self.profile_menu(&chip);
        }
    }

    /// The status bar's live text, from what really runs: the game Home started, the LOD build with its share
    /// done, or other work. `None` when nothing runs.
    fn live_status(&self) -> Option<String> {
        if let Some(since) = self.shell.playing_since {
            return Some(format!(
                "{} · {} · {}",
                msg::PLAYING,
                self.profiles.active().name,
                raul_core::playtime::duration_text(since.elapsed().as_secs())
            ));
        }
        let table = self.jobs.table();
        if let Some(job) = self.shell.lod_job.and_then(|id| table.get(id))
            && matches!(job.state, JobState::Running | JobState::Cancelling)
        {
            let percent = job
                .total
                .filter(|t| *t > 0)
                .map(|t| job.done.min(t) * 100 / t);
            return Some(percent.map_or_else(
                || format!("{}…", msg::BUILDING_LOD),
                |p| format!("{} · {p} %", msg::BUILDING_LOD),
            ));
        }
        (self.jobs.in_flight() > 0).then(|| {
            // A job on its way out says where the Cancel went: that note is worth more than the generic line.
            let stopping = table
                .jobs()
                .iter()
                .any(|j| matches!(j.state, JobState::Cancelling));
            if stopping
                && let Some(note) = &self.shell.status
            {
                return note.clone();
            }
            msg::WORKING.to_owned()
        })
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
        format!("{} {}", msg::ABOUT_VERSION, env!("CARGO_PKG_VERSION")),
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
        PageId::LoadOrder => count.or_else(|| {
            facts
                .order_errors
                .filter(|n| *n > 0)
                .map(|n| NavBadge::Count(widgets::Tone::Warn, n))
        }),
        _ => count,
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
    badge: Option<NavBadge>,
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
        let badge = if badge.is_some() { 34.0 } else { 0.0 };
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
        env!("CARGO_PKG_VERSION"),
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
    use super::*;
    use widgets::Tone;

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

    fn warn(count: u32) -> Attention {
        Attention {
            severity: Severity::Warning,
            count,
        }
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
}
