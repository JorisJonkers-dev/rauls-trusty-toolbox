// SPDX-License-Identifier: GPL-3.0-only
//! The page registry: every page and flow of the minimum viable Toolbox, and what the shell asks of each.
//!
//! The shell owns this file and draws everything around a page: the top bar, the sidebar with its chips, the
//! page header (title, one-line state, tools), the footer and the dialogs. A page draws only its content. Each page
//! has its own file that its owner fills: the [`Page`] implementation, its strings and errors (with
//! [`crate::texts!`] and [`crate::errors!`]) and its [`Fixture`]s. Nothing else needs an edit to change a page.

pub mod benchmarks;
pub mod bug_report;
pub mod collection_choices;
pub mod doctor;
pub mod game_settings;
pub mod home;
pub mod load_order;
pub mod lod;
pub mod lod_settings;
pub mod mod_lists;
pub mod mods;
pub mod mods_install;
pub mod mods_test;
pub mod parts;
pub mod profile_versions;
pub mod settings;
pub mod setup;
mod setup_view;
pub mod side_by_side;
pub mod stability;
pub mod ttw;
pub mod versions;

use crate::catalogue::ErrorText;

/// A long job a page runs, as the shell lists it: what the sidebar and the snackbar show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunningJob {
    /// The job in the job table.
    pub id: raul_ui_model::job::JobId,
    /// What it does, in the words of the snackbar.
    pub label: &'static str,
}
use crate::dialog::Dialogs;
use crate::jobs::Jobs;
use crate::theme::Tokens;
use eframe::egui;
use raul_ui_model::pages::{Attention, View};
use raul_ui_model::toast::Toasts;

/// A stability test that passed, handed to the page that owns the Known stable record (Home).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StabilityPass {
    /// The signature of the setup that was tested (`raul_core::stability::signature`).
    pub signature: String,
    /// What the record says: "80 cells, 40 min, 1 hitch".
    pub label: String,
    /// Unix seconds when it passed.
    pub at_secs: u64,
}

/// The state of the untested-setup banner, see [`ShellState::untested`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Untested {
    /// The setup is tested, empty or its banner was hidden.
    #[default]
    Hidden,
    /// The banner shows.
    Shown,
    /// The person pressed "Not now"; the owner of the record hides the banner.
    Dismissed,
}

/// Whether setup is offered: the player left it by its logo, so Home does not hand the run back to it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SetupOffer {
    /// Home may offer setup on a first run.
    #[default]
    Open,
    /// Left by the logo, until Run setup again.
    Left,
    /// The state file says setup was started and not finished or left: Home hands the run to it once.
    Resume,
}

/// How the Mods page's read of the list went, so the tests pages tell "not read yet" from "read, no mod on".
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ModRead {
    /// The list has not been read yet: there is no setup to test or measure.
    #[default]
    Unread,
    /// The list was read, and [`ShellState::mod_setup`] holds it.
    Read,
    /// The last read failed: [`ShellState::mod_setup`] is empty, and the pages say why rather than "no mod on".
    Failed,
}

/// What the shell shares with the page it draws.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct ShellState {
    /// The Known stable record of the active profile as its owner holds it, for the pages that show it; `None` while no
    /// page owns one (a fixture). Read only: a pass goes to the owner through [`ShellState::stability_passes`].
    pub stability: Option<raul_core::stability::Stability>,
    /// The untested-setup banner: the shell sets `Shown` while the mod setup has no stability test, or a test of it runs
    /// now, and the person has not hidden the banner for it, so any page can show it; a page sets `Dismissed` on "Not
    /// now" for the shell to pass on.
    pub untested: Untested,
    /// The stability test that runs, as its fraction, `None` while none runs. The Stability tests page sets it every
    /// frame; every page that shows the test state reads it, so they all agree.
    pub stability_running: Option<f32>,
    /// Passed stability tests the shell has not handed to the owner of the record yet.
    pub stability_passes: Vec<StabilityPass>,
    /// Setups the person forgot as known stable, by signature, not yet handed to the owner of the record.
    pub stability_forgets: Vec<String>,
    /// Whether the active Profile of the Instance has a stable point the journal can take it back to. Home alone sets it, from its
    /// [`Page::background`], whichever page is open; every page only reads it. It decides whether the untested-setup
    /// banner offers "Revert to last stable".
    pub can_revert_stable: bool,
    /// The game settings as saved, once the Game settings page has them; `None` before. The Game settings page sets it, so
    /// the Benchmarks page can say what a "Same as the game settings" run used.
    pub game_settings: Option<raul_core::game_settings::Values>,
    /// The New Vegas folder the top bar shows, `None` when it is not set (its home is Settings).
    pub new_vegas: Option<String>,
    /// When the game that Home started began, while it runs: the top bar turns Play into Stop with the minutes,
    /// and the status bar says what is playing. Home sets and clears it.
    pub playing_since: Option<std::time::Instant>,
    /// Set by Home while `raul run` starts the game and has not returned: the top bar's Play shows a disabled
    /// "Starting…" instead of a Play that would do nothing (UI-RULES G3: a press is never silent).
    pub starting_game: bool,
    /// Set by the top bar's Stop; Home asks the running game to end and clears it.
    pub stop_requested: bool,
    /// The LOD build that runs, so the status bar can say how far it is. The LOD page sets and clears it.
    pub lod_job: Option<raul_ui_model::job::JobId>,
    /// How up to date the generated LOD is, as the LOD page last checked it; `None` until it did. The LOD page checks in
    /// the background whenever the mods or the load order change, and replaces this only when the new answer is in, so
    /// every page that shows the LOD's status (Home's row, the sidebar) reads it and never sees a gap.
    pub lod_freshness: Option<raul_ui_model::pages::lod::Freshness>,
    /// Whether that check runs now; the LOD page shows a small hint for it, and the last answer stays shown meanwhile.
    pub lod_checking: bool,
    /// How many plugins the LOD leaves out because a master they need is not installed, as the LOD page last read;
    /// Home says so on its LOD row.
    pub lod_left_out: usize,
    /// The Instance folder, as `raul config get instance` derives it from the storage folder; `None` while it is
    /// not known or not set. The shell reads it once at start and again after each `raul config set` or `unset`.
    pub instance: Option<String>,
    /// The polite status line of the footer (UI-RULES G4).
    pub status: Option<String>,
    /// Set when the status line reports a failure: the footer then shows it as an error with a "Copy details"
    /// button. The page that reports a failure sets it; a status line is replaced by the next report.
    pub status_error: Option<ErrorText>,
    /// Why Play is blocked, shown under it and when it is pressed (UI-RULES G3); `None` when it is not.
    pub play_blocked: Option<ErrorText>,
    /// Set by the shell when Play was pressed and is not blocked; the page that starts the game clears it.
    pub play_requested: bool,
    /// A view a page asks the shell to open next.
    pub go_to: Option<View>,
    /// What the palette asked the page that is now open to do; the shell hands it to the page once.
    pub task: Option<Task>,
    /// The engine build the top bar shows beside "Engine"; `None` while nothing has told the shell, and then the
    /// bar shows no version.
    pub engine_version: Option<String>,
    /// The toasts the shell draws at the bottom centre (F-OVERLAY-01). A page pushes with [`ShellState::toast`].
    pub toasts: Toasts,
    /// The time of the frame being drawn, in seconds; the clock the toasts count on.
    pub now: f64,
    /// The changes whose toast had Undo pressed; the page that made the change takes its own and runs the undo.
    pub undone: Vec<raul_ui_model::toast::UndoTarget>,
    /// The names of all profiles, which the setup wizard's profile step checks a new name against.
    pub profile_names: Vec<String>,
    /// The mod setup of the active profile as the Mods page holds it; the Stability tests page tests it. Mods sets it once
    /// the list has been read, so `None` means "not read yet" (or a failed read, see [`ShellState::mod_read`]) and never
    /// "read, no mod on".
    pub mod_setup: Option<raul_core::stability::Setup>,
    /// How the read that gives [`ShellState::mod_setup`] went, so a page can say "still reading" or "could not be read"
    /// instead of "no mod is on" when there is no setup.
    pub mod_read: ModRead,
    /// The name of the active profile, which is the one the wizard names (it may keep its own name).
    pub active_profile: String,
    /// A name the setup wizard gave the active profile, with the Instance it is in; the shell renames it there and
    /// saves the profiles.
    pub rename_profile: Option<(String, String)>,
    /// Set by Settings when "Run setup again" is pressed: the wizard forgets its progress and starts at Welcome.
    pub restart_setup: bool,
    /// The native folder and file dialogs behind the Browse buttons; a shell that is not the real window has none.
    pub picker: crate::picker::Picker,
    /// The player's home folder, where Downloads and Desktop are searched. Only the real window has one, so a test
    /// never reads the files of the person who runs it; a test that needs a home folder gives one of its own.
    pub home: Option<std::path::PathBuf>,
    /// The player left setup by its logo: Home does not offer setup again until Run setup again is pressed.
    pub setup: SetupOffer,
    /// What changed since the current version of the active profile: the changes bar and its dialog (ADR-0025).
    /// `None` while the profile has no version to compare with.
    pub unsaved: Option<crate::changes::Unsaved>,
    /// Set when a change ran from the changes dialog, so the Versions page reads the Profile again when it is shown.
    pub versions_due: bool,
    /// The Nexus Mods key as it was last read, by any page: Settings writes it after every read, save, clear and
    /// check, and the Collections page reads it when nothing has read it yet. `None` until something read it.
    pub nexus_key: Option<raul_ui_model::pages::nexus::KeyStatus>,
}

impl ShellState {
    /// Shows a plain toast: it goes after 3.5 seconds, or when dismissed.
    pub fn toast(&mut self, text: impl Into<String>) {
        self.toasts.push(text, None, self.now);
    }
}

/// What the command palette asks a page to do once the shell has opened it (F-OVERLAY-08): the page runs it the way
/// its own button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Task {
    /// Open the install panel of the Mods page.
    InstallMod,
    /// Show the sort preview of the Load order page.
    SortLoadOrder,
    /// Ask to build the LOD.
    BuildLod,
    /// Check for updates on the Versions page.
    CheckForUpdates,
    /// Open this mod's details with the filters cleared.
    OpenMod(String),
    /// Open the Stability tests page and start the stability test.
    RunStabilityTest,
    /// Ask on the Home page to take the setup back to the last stable one.
    RevertToStable,
    /// Open the Benchmarks page and start the benchmark.
    RunBenchmark,
}

/// What a page knows that the shell shows outside the page: sidebar badges and the header's status pill. Each field
/// is `None` or `false` until the page has read the fact, so the shell never shows a guess.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NavFacts {
    /// Plugins the load order check reports out of order; `None` until it was read.
    pub order_errors: Option<usize>,
    /// Whether the update check found a newer release.
    pub update_available: bool,
    /// How many mods are switched on; `None` until the mod list was read.
    pub enabled_mods: Option<usize>,
    /// Whether the setup now in the Profile passed a stability test; `None` until the mod list was read.
    pub known_stable: Option<bool>,
    /// How many changes the Profile holds that are not saved as a version; the shell fills it in.
    pub unsaved_changes: usize,
}

/// What a page gets while it draws.
pub struct PageCx<'a> {
    /// The theme's colours.
    pub tokens: &'a Tokens,
    /// The state the shell shares.
    pub shell: &'a mut ShellState,
    /// The dialog layer.
    pub dialogs: &'a mut Dialogs,
    /// The jobs: `raul` commands running in the background.
    pub jobs: &'a mut Jobs,
    /// The window, so a page that waits for work of its own can ask for the frame that shows it.
    pub repaint: Option<egui::Context>,
}

/// A page built from the `crate::ui` components, which the frame draws in its own slots (`shell::frame::PageSlots`)
/// without the legacy adapter: the page's bar, its body and what floats over it. The page keeps its state, builds
/// the view data of each part from it, draws the part and acts on what the person did.
pub trait Ported {
    /// Takes in what happened since the last frame, before anything is drawn: the answers of the page's jobs, what the
    /// dialogs answered.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>);

    /// The page's bar, which stays at the top while the body scrolls.
    fn bar(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>);

    /// The page's body, in the page's scrolling area.
    fn body(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>);

    /// What floats over the page area: its dialogs and bars. Drawn last, in the `Ui` of the whole area.
    fn over(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>);
}

/// A page or a flow.
pub trait Page {
    /// The page as drawn in the frame's slots, when it is built from the `crate::ui` components; the legacy adapter
    /// draws every other page ([`Page::ui`]).
    fn ported(&mut self) -> Option<&mut dyn Ported> {
        None
    }

    /// Which view it is.
    fn view(&self) -> View;

    /// Its title, from the catalogue.
    fn title(&self) -> &'static str;

    /// The one-line state of its header ("3 of 6 blocks out of date"; UI-RULES A1). A ported page has its status in
    /// its bar.
    fn state_line(&self) -> String {
        String::new()
    }

    /// The state line as parts with a tone of their own (the demo's Load order line has orange counts); when a
    /// page gives none, the header shows [`Page::state_line`] plain.
    fn state_parts(&self) -> Vec<crate::widgets::SubPart<'_>> {
        Vec::new()
    }

    /// The tone of the status icon before the header's state line (the demo's coloured mark); none by default.
    fn state_tone(&self) -> Option<crate::widgets::Tone> {
        None
    }

    /// What needs attention, shown as a chip in the sidebar (UI-RULES G2).
    fn attention(&self) -> Option<Attention> {
        None
    }

    /// What the page knows for the sidebar badges and the header's status pill; nothing by default.
    fn nav_facts(&self) -> NavFacts {
        NavFacts::default()
    }

    /// The page tools at the right of its header; at most one primary button (UI-RULES A1).
    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let _ = (ui, cx);
    }

    /// What stays in view above the scrolling content, such as the steps of a flow; nothing by default.
    fn pinned(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let _ = (ui, cx);
    }

    /// Draws the page's content, for a page the legacy adapter draws; a ported page draws itself in [`Ported`].
    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let _ = (ui, cx);
    }

    /// Takes the state the window read at start; a page that keeps something between runs overrides it.
    fn restore(&mut self, state: &crate::store::AppState) {
        let _ = state;
    }

    /// Puts what the page keeps between runs into `state`, for the save after a frame that changed it.
    fn capture(&self, state: &mut crate::store::AppState) {
        let _ = state;
    }

    /// Whether a run goes on whose result belongs to the profile it started in. Until it ends, the pages keep the data of
    /// that profile, also when another one becomes active.
    fn holds_profile(&self) -> bool {
        false
    }

    /// The Known stable record this page owns, if it is the one that does; the shell shares it with the other pages.
    fn stability(&self) -> Option<&raul_core::stability::Stability> {
        None
    }

    /// Whether the mod setup is untested and its banner not hidden, if this page owns the Known stable record.
    fn untested_setup(&self) -> bool {
        false
    }

    /// Hides the untested-setup banner until the setup changes, if this page owns the Known stable record.
    fn dismiss_untested(&mut self) {}

    /// Takes the stability tests that passed, if this page owns the Known stable record; the shell offers them to every
    /// page and the owner records them.
    fn record_passes(&mut self, passes: &[StabilityPass]) {
        let _ = passes;
    }

    /// Takes the setups forgotten as known stable, if this page owns the Known stable record.
    fn forget_passes(&mut self, signatures: &[String]) {
        let _ = signatures;
    }

    /// The mods the palette lists (F-OVERLAY-08); only the Mods page has any.
    fn palette_mods(&self) -> Vec<raul_ui_model::palette::ModRef> {
        Vec::new()
    }

    /// Work the page does every frame whichever page is open: following a game it started, taking the answers of
    /// its jobs. The shell calls it for every page before it draws the current one. Nothing by default.
    fn background(&mut self, cx: &mut PageCx<'_>) {
        let _ = cx;
    }

    /// The long jobs this page runs now, for the sidebar's spinner and the floating snackbar (every page shows the
    /// same). A job whose Cancel was pressed is no longer listed. Nothing by default.
    fn running_jobs(&self) -> Vec<RunningJob> {
        Vec::new()
    }

    /// Cancel was pressed on the snackbar of the job `id`: stops it as the page's own Cancel would.
    fn cancel_running(&mut self, id: raul_ui_model::job::JobId, cx: &mut PageCx<'_>) {
        let _ = (id, cx);
    }

    /// The window is quitting and stops the page's jobs: what the page then records about them says they were interrupted
    /// by the quit, not cancelled by the person. Nothing by default.
    fn quitting(&mut self) {}

    /// Runs what the palette asked, as the page's own button would; returns whether it did. A page that cannot
    /// right now (nothing to sort, no Instance) does nothing.
    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        let _ = (task, cx);
        false
    }

    /// Its strings, for the catalogue checks.
    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Its errors, for the catalogue checks.
    fn errors(&self) -> &'static [ErrorText] {
        &[]
    }
}

/// A named state of a page that the tests run (UI-RULES S1): empty, loading, error, long text, large
/// list, done.
pub struct Fixture {
    /// The state's name; `examples/pictures.rs` draws it as `<view>/<view>-<name>.png`.
    pub name: &'static str,
    /// The page in that state.
    pub page: Box<dyn Page>,
    /// The shell state around it.
    pub shell: ShellState,
}

impl Fixture {
    /// A fixture of `page` with an empty shell state.
    pub fn new(name: &'static str, page: impl Page + 'static) -> Fixture {
        Fixture {
            name,
            page: Box::new(page),
            shell: ShellState::default(),
        }
    }
}

/// Every page and flow, each in its starting state: the sidebar pages in their order, then the flows.
pub fn registry() -> Vec<Box<dyn Page>> {
    vec![
        Box::new(home::Home::default()),
        Box::new(benchmarks::BenchmarksPage::default()),
        Box::new(stability::StabilityPage::default()),
        Box::new(game_settings::GameSettings::default()),
        Box::new(mods::Mods::default()),
        Box::new(mod_lists::ModLists::default()),
        Box::new(profile_versions::ProfileVersions::default()),
        Box::new(load_order::LoadOrder::default()),
        Box::new(lod::Lod::default()),
        Box::new(side_by_side::SideBySidePage::default()),
        Box::new(versions::Versions::default()),
        Box::new(doctor::Doctor::default()),
        Box::new(settings::Settings::default()),
        Box::new(setup::Setup::default()),
        Box::new(ttw::Ttw::default()),
        Box::new(lod_settings::LodSettings::default()),
    ]
}

/// The fixtures with a dialog open over a page (see [`mods::dialog_fixtures`]).
pub fn dialog_fixtures() -> Vec<Fixture> {
    mods::dialog_fixtures()
}

/// Every page's fixtures.
pub fn fixtures() -> Vec<Fixture> {
    [
        home::fixtures(),
        benchmarks::fixtures(),
        stability::fixtures(),
        game_settings::fixtures(),
        mods::fixtures(),
        mod_lists::fixtures(),
        load_order::fixtures(),
        lod::fixtures(),
        profile_versions::fixtures(),
        side_by_side::fixtures(),
        versions::fixtures(),
        doctor::fixtures(),
        settings::fixtures(),
        setup::fixtures(),
        ttw::fixtures(),
        lod_settings::fixtures(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Draws the content of a page that is not built yet.
pub fn stub(ui: &mut egui::Ui) {
    ui.weak(crate::catalogue::STUB_BODY);
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};
    use raul_ui_model::pages::{Flow, PageId};

    #[test]
    fn the_registry_has_every_page_in_order_then_the_flows() {
        covers(&[ids::gui::shell::PAGES_IN_ORDER]);
        let views: Vec<View> = registry().iter().map(|p| p.view()).collect();
        let mut expected: Vec<View> = PageId::ALL.into_iter().map(View::Page).collect();
        expected.extend(Flow::ALL.into_iter().map(View::Flow));
        assert_eq!(views, expected);
    }

    #[test]
    fn every_view_has_a_title_and_a_fixture() {
        let fixtures = fixtures();
        for page in registry() {
            assert_ne!(page.title(), "");
            assert!(
                fixtures.iter().any(|f| f.page.view() == page.view()),
                "{:?} has no fixture",
                page.view()
            );
        }
    }

    #[test]
    fn fixture_names_are_unique_per_view() {
        let mut seen = std::collections::HashSet::new();
        for f in fixtures() {
            assert!(
                seen.insert((f.page.view(), f.name)),
                "{:?}/{} twice",
                f.page.view(),
                f.name
            );
        }
    }
}
