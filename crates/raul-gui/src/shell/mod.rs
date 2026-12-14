// SPDX-License-Identifier: GPL-3.0-only
//! The app shell: the window that holds the pages. [`frame`] draws the frame of the demo's `App.vue` from
//! `crate::ui` (top bar, sidebar, page container, footer) out of plain view data and hands back what the person did;
//! [`App`] builds that data from what it knows, acts on the events, and keeps the rest of the window going: the
//! dialogs, the palette, the toasts, quitting, the profiles, and what runs behind the pages.
//!
//! One concern per file: [`frame`] the seam, [`nav`] the sidebar's items and dots, [`play`] the Play button,
//! [`status`] the footer's line, [`history`] Back and Forward, `legacy_page` an old page inside the new container,
//! `profiles` the profile menu and its dialogs, `toasts` the toast layer, `palette` the palette and Shortcuts, `quit`
//! quitting, `watch` the Instance and versions reads, `versions_changes` the changes dialog's commands, and [`helpers`]
//! the old helpers the pages still draw with.

pub mod frame;
pub mod helpers;
pub mod history;
pub mod legacy_page;
pub mod nav;
pub mod palette;
pub mod play;
pub mod profiles;
pub mod quit;
pub mod status;
pub mod toasts;
pub mod versions_changes;
pub mod watch;

pub use helpers::*;
pub use quit::QUIT_ACTION;
pub use toasts::{snack_indicator, toast_frame};
pub use watch::instance_of;

use crate::catalogue as msg;
use crate::changes::Unsaved;
use crate::dialog::{Answer, Dialog, Dialogs};
use crate::jobs::Jobs;
use crate::overlays::Overlays;
use crate::pages::{self, NavFacts, Page, PageCx, SetupOffer, ShellState, Untested};
use crate::store::{AppState, DEFAULT_PROFILE, ProfileData, Store};
use crate::theme::{self, Tokens};
use eframe::egui;
use frame::{FrameEvents, Mode, Press, ShellView};
use play::PlayPress;
use profiles::default_profiles;
use quit::Quit;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_model::profiles::{Profile, Profiles};
use raul_ui_model::toast::UndoTarget;
use std::collections::BTreeMap;
use versions_changes::PendingChange;
use watch::{InstanceLookup, VersionsWatch};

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
    /// The views behind and ahead of the one on show, for Back and Forward.
    history: history::History,
    /// The popup of the profile menu, once the top bar's chip has been drawn.
    profile_popup: Option<egui::Id>,
}

impl std::fmt::Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("view", &self.view)
            .finish_non_exhaustive()
    }
}

/// The engine build every fixture's pages know unless the fixture sets its own.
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
            history: history::History::default(),
            profile_popup: None,
        }
    }

    /// The shell with what the state file holds: the display and the section folds go into `ctx` (which is set up
    /// with that display), the pages get their data, and every later change is saved. A missing or damaged file
    /// gives the defaults.
    #[must_use]
    pub fn with_store(mut self, mut store: Store, ctx: &egui::Context) -> App {
        let state = store.load();
        crate::set_up_with(ctx, state.shared.appearance);
        pages::shared::set_folds(ctx, state.shared.folds.clone());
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
        state.shared.folds = pages::shared::folds(ctx);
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
        // The pages show the engine build as the design demo does, whatever a page's fixture gives.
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
        self.history.follow(self.view);
        let shell = self.shell_view(&ctx);
        let events = self.draw_frame(ui, &shell);
        self.frame_events(&ctx, &events);
        let t = self.tokens;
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
        // Alt+Left and Alt+Right go back and forward, as the demo's history does, once setup is done.
        if self.view != View::Flow(Flow::Setup) {
            let (back, forward) = ctx.input(|i| {
                let alt = i.modifiers.alt && !i.modifiers.ctrl && !i.modifiers.command;
                (
                    alt && i.key_pressed(egui::Key::ArrowLeft),
                    alt && i.key_pressed(egui::Key::ArrowRight),
                )
            });
            if back {
                self.go_back();
            }
            if forward {
                self.go_forward();
            }
        }
    }

    /// Goes to the view before the one on show.
    fn go_back(&mut self) {
        if let Some(view) = self.history.back() {
            self.view = view;
        }
    }

    /// Goes to the view after the one on show.
    fn go_forward(&mut self) {
        if let Some(view) = self.history.forward() {
            self.view = view;
        }
    }

    /// What the frame shows now.
    fn shell_view(&self, ctx: &egui::Context) -> ShellView {
        let view = self.view;
        let facts = self.facts();
        let busy: Vec<PageId> = self
            .running()
            .iter()
            .map(|r| legacy_page::header_icon(r.view))
            .collect();
        let pages = &self.pages;
        let dot_of = |page: PageId| {
            let attention = pages
                .iter()
                .find(|p| p.view() == View::Page(page))
                .and_then(|p| p.attention());
            nav::nav_dot(page, attention.as_ref(), &facts)
        };
        let blocked = self.play_block();
        let state = crate::play_state::play_state(&crate::play_state::PlayFacts {
            playing: self.shell.playing_since.is_some(),
            starting: self.shell.starting_game,
            job: crate::play_state::game_job(self.jobs.table()),
            blocked,
        });
        let played = self
            .shell
            .playing_since
            .map_or(0, |s| s.elapsed().as_secs());
        if state == crate::play_state::PlayState::Playing {
            // Stop counts the time played.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        let footer = self.footer_view();
        if footer.tone == status::Tone::Busy {
            // The line follows the work that runs.
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        let title = self
            .pages
            .iter()
            .find(|p| p.view() == view)
            .map_or_else(String::new, |p| p.title().to_owned());
        ShellView {
            mode: if view == View::Flow(Flow::Setup) {
                Mode::Setup
            } else {
                Mode::App
            },
            profile: self.profiles.active().name.clone(),
            can_back: self.history.can_back(),
            can_fwd: self.history.can_fwd(),
            profile_open: self
                .profile_popup
                .is_some_and(|id| egui::Popup::is_id_open(ctx, id)),
            play: play::play_button(&state, played),
            nav: nav::nav_groups(view, dot_of, &busy),
            cur: nav::current_id(view).to_owned(),
            footer,
            page_key: view.slug().to_owned(),
            title,
        }
    }

    /// Acts on what the person did in the frame.
    fn frame_events(&mut self, ctx: &egui::Context, events: &FrameEvents) {
        if let Some(chip) = &events.profile_chip {
            self.profile_popup = Some(egui::Popup::default_response_id(chip));
            self.profile_menu(chip);
        }
        match events.press {
            Some(Press::Nav(page) | Press::Play(PlayPress::Show(page))) => {
                self.view = View::Page(page);
            }
            Some(Press::Back) => self.go_back(),
            Some(Press::Forward) => self.go_forward(),
            Some(Press::Search) => self.open_palette(),
            Some(Press::Play(PlayPress::Play)) => self.play(None),
            Some(Press::Play(PlayPress::Stop)) => self.shell.stop_requested = true,
            Some(Press::LeaveSetup) => {
                // Home must not send the player back into setup; what setup started keeps running.
                self.shell.setup = SetupOffer::Left;
                self.view = View::Page(PageId::Home);
            }
            Some(Press::Shortcuts) => self.overlays.open_shortcuts(),
            // A status line that reports a failure is an error surface too: its details can be copied.
            Some(Press::CopyDetails(why)) => {
                ctx.copy_text(copy_text(why.what, why.what, why.detail));
            }
            None => {}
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

#[cfg(test)]
mod tests {
    use super::legacy_page::{PAGE_SCROLL_PROBE, PageScroll, TASK_NOT_NOW, TASK_WAIT_FRAMES};
    use super::versions_changes::CHANGES_NO_INSTANCE;
    use super::*;
    use crate::changes::Request;
    use crate::layout::PAGE_END_ROOM as CONTENT_BOTTOM;
    use crate::pages::Task;
    use egui_kittest::kittest::Queryable;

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
            // A job a page starts on its own (and the shell's own startup reads) answers from another thread, and
            // the frame that takes the answer is not a repaint nobody asked for. Wait on exactly that, however slow
            // the runner is: every job has ended and a frame has taken its answer without starting another one.
            // A job that never ends is work in progress, and the check below judges it as such.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            loop {
                let ended = h
                    .state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(10));
                h.run_steps(3);
                let rests = h.state_mut().wait_for_jobs(std::time::Duration::ZERO);
                if (ended && rests) || std::time::Instant::now() >= deadline {
                    break;
                }
            }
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
            "play-checking",
            "running",
            "install-installing",
            "loading",
            "waiting-for-file",
            "installing",
            "downloading",
            "sorting",
            "applying",
            "generating",
            "generating-objects",
            "update-checking",
            "update-installing",
            "update-downloading",
            "engine-updating",
            // System: the rules update runs (their status turns), and the folders are read.
            "engine-dev-build",
            "update-all-chained",
            "folders-reading",
            "demo-running",
            "saving",
            "reading",
            "game-looking",
            "engine-working",
            "file-search",
            "installing-no-estimate",
            "cancelling",
            "run-in-progress",
            "settings-loading",
            "settings-run-in-progress",
            // The top bar's Play is a busy button while `raul run` is on its way (the demo's turning `ui-busy`).
            "starting",
            // The wizard's working steps draw the demo's step bar and its spinner while a job runs.
            "ttw-installing",
            "lod-building",
            "mods-installing",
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
