// SPDX-License-Identifier: GPL-3.0-only
//! The location pictures of the Side by side page: the places the engine took pictures of, the sets of every profile
//! and each of their versions, two pictures side by side or one, a zoom and a pan the pictures share.
//!
//! The pictures are the ones the engine stored under raul's data folder (`raul scene run`, see
//! [`raul_ui_service::pictures`]); the Toolbox keeps no copy. Listing the sets and decoding a picture happen on threads of
//! their own ([`super::loader`]), and a missing or damaged file shows what is wrong with it in place of the picture.
//!
//! The page draws in the frame's slots: each frame it takes in what happened (the listings, the run, the keys), builds the
//! [`Snapshot`](super::view::Snapshot) once, draws its bar and its body from it, and applies the [`Act`]s that come back.

use super::loader::Loader;
use super::ui::{self, Acts};
use super::view::{self, Act, ErrorView, Inputs, Listed, Snapshot, Which};
use super::{
    COPY_ERROR, EXPORT_DONE, EXPORT_FAILED, EXPORT_FILE, EXPORT_LOG_TITLE, NO_DATA_FOLDER, PIC_NEW,
    PICS_BUSY_TOAST, STOPPING_PICS,
};
use crate::pages::PageCx;
use crate::pages::mods_test::{REASON_UNKNOWN, refused_reason};
use crate::pages::shared::Visits;
use crate::ui::picture::View as Zoom;
use eframe::egui;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::side_by_side::State;
use raul_ui_service::pictures::{
    PictureSet, PicturesRequest, failed_place, new_run_folder, parse_result, picture_places,
    run_log, scene_folder, taken_places,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What the dialog of Export log is asked for, to take its answer.
const EXPORT_TAG: &str = "pictures.export-log";

/// The card's state: what it shows, the sets it knows and the run that takes new ones.
#[derive(Debug, Default)]
pub struct PicturesTab {
    /// What is chosen: the place, the two pictures, the zoom.
    pub state: State,
    /// The sets found under each profile's scene folder.
    found: HashMap<PathBuf, Vec<PictureSet>>,
    /// The scene folders of the profiles now; the listings are read from these.
    scenes: Vec<PathBuf>,
    /// The scene folders a listing on its way is of.
    reading: Vec<PathBuf>,
    /// What each listing on its way was asked for: the folder and the frame that asked. A listing that comes back is
    /// kept only when the folder still wants one asked for in a frame not older than the answer.
    asked: Vec<(PathBuf, u64)>,
    /// Counts the frames, so a listing asked for by a frame is told from one asked for by another.
    frame: u64,
    /// The frame the request for the folders stands from: a listing asked for before it does not answer it.
    stale_at: u64,
    /// The folders a listing asked for since the request has answered: the request is met once every folder is here.
    fresh: Vec<PathBuf>,
    /// The sets must be listed again.
    stale: bool,
    /// Notices when the card is shown again: its folders are read then, not on a timer.
    visits: Visits,
    loader: Loader,
    /// The zoom and the pan the pictures share.
    zoom: Zoom,
    /// The menu that chooses the profile of a picture is open.
    profiles_open: Option<Which>,
    /// What this frame draws, built once a frame.
    snap: Option<Snapshot>,
    job: Option<JobId>,
    /// When the run started, in the seconds of the window's clock.
    started: Option<f64>,
    stopping: bool,
    /// The profile the run under way takes pictures for, until it ends: the one the frame asked about, not the active one.
    taken_for: Option<String>,
    /// Why the last run that takes pictures could not start or finish, until the next one starts.
    pub error: Option<String>,
    /// How many sets the card lists, for the page's header.
    pub count: usize,
    /// The folder the run under way writes to, and the folder of the one that failed last.
    run_out: Option<PathBuf>,
    failed_out: Option<PathBuf>,
    /// The log of the failed round is shown, and its text as it was read.
    log_open: bool,
    log_text: Option<String>,
}

impl PicturesTab {
    /// Whether a run that takes pictures is going.
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Holds the card's listings on their way while the returned switch is set, so the window's tests can see the card
    /// with a folder it is still reading.
    #[doc(hidden)]
    pub fn hold_listings(&self) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        std::sync::Arc::clone(&self.loader.hold)
    }

    /// Holds the listings before the card's first frame, so a test can set up a listing that is already on its way when
    /// the card opens. Returns the switch that lets the listings go.
    #[doc(hidden)]
    pub fn hold_listings_from_start(&mut self) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        self.loader.hold = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
        std::sync::Arc::clone(&self.loader.hold)
    }

    /// Every set of the profiles, oldest first; with no data folder there are none.
    pub fn listed(&self, data: Option<&Path>, profiles: &[String]) -> Vec<Listed> {
        let Some(data) = data else {
            return Vec::new();
        };
        let mut all: Vec<Listed> = profiles
            .iter()
            .flat_map(|profile| {
                self.found
                    .get(&scene_folder(data, profile))
                    .into_iter()
                    .flatten()
                    .map(|set| Listed {
                        key: format!("{profile}/{}", set.id),
                        profile: profile.clone(),
                        set: set.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        all.sort_by(|a, b| {
            a.set
                .taken_at
                .cmp(&b.set.taken_at)
                .then_with(|| a.profile.cmp(&b.profile))
        });
        all
    }

    /// How many sets were read, for the tests that wait for the folders to be read.
    #[cfg(test)]
    fn findings(&self) -> usize {
        self.found.values().map(Vec::len).sum()
    }

    /// Asks for the folders to be read again: the request stands from this frame, so a listing already on its way does
    /// not answer it.
    fn ask(&mut self) {
        self.stale = true;
        self.stale_at = self.frame;
        self.fresh.clear();
    }

    /// Takes the listings that came back, and starts new ones when the profiles' folders changed, were never read, or
    /// the card is shown again. The folders are not walked on a timer: while the page sits open, nothing is read until
    /// something asks for it.
    fn sync(&mut self, ctx: &egui::Context, data: Option<&Path>, profiles: &[String]) {
        self.frame += 1;
        let scenes: Vec<PathBuf> = data.map_or_else(Vec::new, |d| {
            profiles.iter().map(|p| scene_folder(d, p)).collect()
        });
        if self.scenes != scenes {
            self.found.retain(|scene, _| scenes.contains(scene));
            self.scenes = scenes;
            self.ask();
        }
        for (scene, sets) in self.loader.pump(ctx) {
            let Some(at) = self.reading.iter().position(|reading| *reading == scene) else {
                // A listing nobody waits for: the folder was dropped while it was on its way.
                continue;
            };
            let asked = self.asked.remove(at).1;
            self.reading.remove(at);
            // A listing asked for before the folders changed may be missing what the request is about: the request
            // stands, and the folder is asked for again once this answer is out of the way.
            if self.scenes.contains(&scene) && asked >= self.stale_at {
                if !self.fresh.contains(&scene) {
                    self.fresh.push(scene.clone());
                }
                self.found.insert(scene, sets);
            }
        }
        if !self.scenes.is_empty() && self.stale {
            // The request is met once every folder has a listing asked for after it. A folder with no listing on its way
            // is asked now; one whose listing on its way is older than the request is asked again when that one is back.
            for scene in &self.scenes {
                if self.fresh.contains(scene) || self.reading.contains(scene) {
                    continue;
                }
                self.loader.scan(ctx, scene);
                self.reading.push(scene.clone());
                self.asked.push((scene.clone(), self.frame));
            }
            self.stale = !self.scenes.iter().all(|scene| self.fresh.contains(scene));
        }
    }

    /// Follows the run that takes pictures: the card knows when it ends, whichever page is open.
    pub fn follow(&mut self, cx: &mut PageCx<'_>) {
        let Some(id) = self.job else {
            return;
        };
        if !cx.jobs.is_over(id) {
            // The run brings the frames its progress needs: while it goes, nothing here asks for another.
            return;
        }
        self.job = None;
        self.started = None;
        if std::mem::take(&mut self.stopping) {
            self.taken_for = None;
            self.ask();
            return;
        }
        let done = cx
            .jobs
            .output(id)
            .filter(|o| o.code == Some(0))
            .and_then(|o| parse_result(&o.stdout));
        if done.is_some() {
            // The run names the profile it took pictures for: the frame that asked may show another one.
            let name = self
                .taken_for
                .take()
                .unwrap_or_else(|| cx.shell.active_profile.clone());
            cx.shell.toast(PIC_NEW.replace("{name}", &name));
            self.ask();
            self.error = None;
            self.run_out = None;
            // The new set is the one to look at, against the one that was newest.
            self.state.a = self.state.b.take();
            self.state.b = None;
            return;
        }
        let why = cx.jobs.output(id).map_or_else(
            || {
                cx.jobs
                    .failure(id)
                    .map_or_else(|| REASON_UNKNOWN.to_owned(), |f| f.what.clone())
            },
            super::super::shared::failure_of,
        );
        self.error = Some(why);
        self.taken_for = None;
        // The failed round keeps its pictures: list them again, and keep the log for the card.
        self.failed_out = self.run_out.take();
        self.log_open = false;
        self.log_text = None;
        self.ask();
    }

    /// Starts the run that takes pictures of `profile` at `instance`, or says why it did not: a press that starts
    /// nothing says why.
    fn take(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, profile: &str, instance: &str) {
        if self.job.is_some() {
            self.refused(cx, PICS_BUSY_TOAST);
            return;
        }
        let Some(data) = cx.jobs.data_folder() else {
            self.refused(cx, NO_DATA_FOLDER);
            return;
        };
        let out = new_run_folder(&scene_folder(&data, profile), now_secs());
        self.run_out = Some(out.clone());
        let request = PicturesRequest {
            instance: Some(instance.into()),
            profile: Some(profile.to_owned()),
            out,
        };
        match cx.jobs.start_pictures(&request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(ctx.input(|i| i.time));
                self.stopping = false;
                self.taken_for = Some(profile.to_owned());
                self.error = None;
                ctx.request_repaint();
            }
            Err(e) => self.refused(cx, refused_reason(&e)),
        }
    }

    /// Says why a press that takes pictures started no run, and nothing else: the button that was pressed was offered by
    /// the page, so no reason the page has already said on it belongs in a second line. The next frame shows the words.
    fn refused(&mut self, cx: &mut PageCx<'_>, why: &str) {
        self.error = Some(why.to_owned());
        cx.repaint
            .clone()
            .as_ref()
            .inspect(|ctx| ctx.request_repaint());
    }

    /// The run that takes pictures, while one goes and was not asked to stop.
    pub fn running(&self) -> Option<JobId> {
        self.job.filter(|_| !self.stopping)
    }

    /// Cancel on the snackbar of the job `id`.
    pub fn cancel_running(&mut self, id: JobId, cx: &mut PageCx<'_>) {
        if self.job == Some(id) {
            self.cancel(cx);
        }
    }

    /// Cancel: the job ends at its next safe point.
    fn cancel(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            cx.shell.status = Some(STOPPING_PICS.to_owned());
        }
    }

    /// Takes in what happened since the last frame, then builds the snapshot the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let data = cx.jobs.data_folder();
        let profiles = cx.shell.profile_names.clone();
        // Shown again after another page: the folders may have changed while the card was away.
        if self.visits.returned(ctx) {
            self.ask();
        }
        self.sync(ctx, data.as_deref(), &profiles);
        let listed = self.listed(data.as_deref(), &profiles);
        self.count = listed.len();
        let keys: Vec<String> = listed.iter().map(|l| l.key.clone()).collect();
        let places = view::places_of(&listed);
        self.state.settle_place(&places);
        // The frames choose their sets once every folder has answered. A listing still on its way may hold a newer
        // set, and which folder answers first differs from run to run: a choice made on a part of the sets would stay.
        if !self.stale {
            self.state.settle_sets(&keys);
        }
        self.take_export(cx);
        self.step_with_keys(ctx, &places);
        let refusal = view::take_refusal(
            data.is_some(),
            cx.shell.instance.is_some(),
            crate::pages::mods_test::game_busy(cx.jobs, cx.shell),
        );
        let error = self.error_view();
        let job = self.job.is_some().then(|| {
            let secs = self.started.map_or(0, |at| elapsed_secs(ctx, at));
            let taken = self.run_out.as_deref().map_or_else(Vec::new, taken_places);
            // The seconds on the card move while the run goes.
            ctx.request_repaint_after(Duration::from_millis(250));
            view::job_view(secs, &picture_places(), &taken)
        });
        let inputs = Inputs {
            listed: &listed,
            profiles: &profiles,
            active: &cx.shell.active_profile,
            place: self.state.place.as_deref(),
            compare: self.state.compare,
            a: self.state.a.as_deref(),
            b: self.state.b.as_deref(),
            zoom: self.zoom,
            refusal,
            running: self.job.is_some(),
            profiles_open: self.profiles_open,
            error,
            job,
        };
        let loader = &mut self.loader;
        self.snap = Some(view::snapshot(&inputs, &places, &mut |file| {
            loader.get(file).clone()
        }));
    }

    /// Left and Right step through the locations, while no field wants the keys.
    fn step_with_keys(&mut self, ctx: &egui::Context, places: &[String]) {
        // A zoomed picture that has the focus takes the arrows to move itself.
        if ctx.egui_wants_keyboard_input()
            || (self.zoom.zoom > 1.0 && ctx.memory(egui::Memory::focused).is_some())
        {
            return;
        }
        let (left, right) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
            )
        });
        if left != right {
            self.state.step_place(places, right);
            self.zoom = Zoom::default();
        }
    }

    /// Reads the log of the failed round once, when there is one to read.
    fn read_log(&mut self) {
        if self.log_text.is_none() {
            self.log_text = self
                .failed_out
                .as_deref()
                .and_then(run_log)
                .and_then(|log| std::fs::read_to_string(log).ok());
        }
    }

    /// The card of the last round that did not end well, with what the page knows of it.
    fn error_view(&mut self) -> Option<ErrorView> {
        let why = self.error.clone()?;
        self.read_log();
        let said = self.log_text.as_deref().and_then(failed_place);
        Some(view::error_view(
            &why,
            said.as_ref()
                .map(|(place, said)| (place.as_str(), said.as_str())),
            self.log_text.as_deref(),
            self.log_open,
            self.failed_out.is_some(),
        ))
    }

    /// Does what the person did.
    fn apply(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            self.apply_one(ctx, cx, act);
        }
    }

    fn apply_one(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, act: Act) {
        match act {
            Act::Take(profile) => {
                let profile = profile.unwrap_or_else(|| cx.shell.active_profile.clone());
                if let Some(instance) = cx.shell.instance.clone() {
                    self.take(ctx, cx, &profile, &instance);
                }
            }
            Act::Cancel => self.cancel(cx),
            Act::Place(place) => {
                self.state.choose_place(&place);
                self.zoom = Zoom::default();
            }
            Act::Compare(compare) => {
                self.state.compare = compare;
                self.profiles_open = None;
            }
            Act::OpenProfiles(which) => self.profiles_open = Some(which),
            Act::CloseProfiles => self.profiles_open = None,
            Act::Pick(which, key) => match which {
                Which::A => self.state.a = Some(key),
                Which::B => self.state.b = Some(key),
            },
            Act::Zoom(wheel) => self.zoom.zoom_by(wheel.by, wheel.x, wheel.y),
            Act::Pan(delta) => self.zoom.pan_by(delta.x, delta.y),
            Act::ResetZoom => self.zoom = Zoom::default(),
            Act::Copy => {
                if let Some(error) = self.error_view() {
                    ctx.copy_text(error.copy);
                    cx.shell.toast(COPY_ERROR);
                }
            }
            Act::ToggleLog => self.log_open = !self.log_open,
            Act::ExportLog => {
                let start = Some(raul_ui_model::pages::ttw::default_downloads(
                    cx.shell.home.as_deref(),
                ));
                let ask = crate::picker::Ask::save(EXPORT_LOG_TITLE, EXPORT_FILE, &["txt"], start);
                cx.shell.picker.ask(EXPORT_TAG, ask, Some(ctx.clone()));
            }
        }
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the snapshot is built once,
    /// and the slots draw it and act on what the person pressed.
    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(ui.ctx(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { tab: self, cx })
    }

    /// Writes the log where the dialog of Export log said (where no dialog can open: the Downloads folder) and says so.
    fn take_export(&mut self, cx: &mut PageCx<'_>) {
        let path = match cx.shell.picker.take(EXPORT_TAG) {
            Some(crate::picker::Reply::Chosen(path)) => path,
            Some(crate::picker::Reply::Unavailable) => {
                raul_ui_model::pages::ttw::default_downloads(cx.shell.home.as_deref())
                    .join(EXPORT_FILE)
            }
            Some(crate::picker::Reply::Cancelled) | None => return,
        };
        let text = self.log_text.clone().unwrap_or_default();
        let said = match std::fs::write(&path, text) {
            Ok(()) => format!("{EXPORT_DONE}: {}", path.display()),
            Err(e) => format!("{EXPORT_FAILED}: {e}"),
        };
        cx.shell.toast(said);
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    tab: &'a mut PicturesTab,
    cx: &'a mut PageCx<'b>,
}

impl Slots<'_, '_> {
    /// Draws one slot from the snapshot and applies what came back.
    fn slot(&mut self, ui: &mut egui::Ui, draw: impl FnOnce(&mut egui::Ui, &Snapshot, &Acts)) {
        let Some(snap) = self.tab.snap.take() else {
            return;
        };
        let acts = Acts::default();
        draw(ui, &snap, &acts);
        self.tab.snap = Some(snap);
        let ctx = ui.ctx().clone();
        self.tab.apply(&ctx, self.cx, acts.take());
    }
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        self.slot(ui, |ui, snap, acts| {
            ui.push_id("side-by-side-bar", |ui| ui::bar(ui, &snap.bar, acts));
        });
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        self.slot(ui, |ui, snap, acts| ui::body(ui, &snap.body, acts));
    }

    fn over(&mut self, _ui: &mut egui::Ui) {}
}

/// The whole seconds from `since` to now, on the window's clock.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn elapsed_secs(ctx: &egui::Context, since: f64) -> u64 {
    let now = ctx.input(|i| i.time);
    // A whole number of seconds is what the card shows; a clock that went back shows none.
    (now - since).max(0.0) as u64
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::picture::View as Zoom;
    use std::sync::Arc;
    use std::time::Instant;

    /// A window of `PictureRunner` and the `Exec` behind it whose every command lands in `calls`, counted by [`Tally`].
    #[derive(Default)]
    struct Tally {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for Tally {
        fn run(&self, args: &[String]) -> Result<raul_ui_service::Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            Ok(raul_ui_service::Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn a_press_that_starts_no_run_says_why() {
        let tally = Arc::new(Tally::default());
        // A window with nowhere to keep pictures: the press has nothing to write to, and does not just do nothing.
        let mut jobs = crate::jobs::Jobs::new(tally);
        let tokens = crate::theme::DARK;
        let mut shell = crate::pages::ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let ctx = egui::Context::default();
        let mut tab = PicturesTab::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut cx = crate::pages::PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: Some(ctx.clone()),
            };
            tab.take(ui.ctx(), &mut cx, "Default", "/an/instance");
        });
        output.textures_delta.clear();
        assert_eq!(
            tab.error.as_deref(),
            Some(NO_DATA_FOLDER),
            "a press that starts nothing says why"
        );
    }

    /// Runs `f` with a page context that has no data folder, as the first frames of a window do.
    fn with_cx<R>(f: impl FnOnce(&egui::Context, &mut PageCx<'_>) -> R) -> R {
        let tally = Arc::new(Tally::default());
        let mut jobs = crate::jobs::Jobs::new(tally);
        let tokens = crate::theme::DARK;
        let mut shell = crate::pages::ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let ctx = egui::Context::default();
        let mut cx = crate::pages::PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: Some(ctx.clone()),
        };
        f(&ctx, &mut cx)
    }

    #[test]
    fn what_the_person_did_changes_what_the_card_shows() {
        with_cx(|ctx, cx| {
            let mut tab = PicturesTab::default();
            tab.apply(
                ctx,
                cx,
                vec![
                    Act::Compare(raul_ui_model::pages::side_by_side::Compare::Single),
                    Act::OpenProfiles(Which::A),
                    Act::Pick(Which::A, "Default/x".into()),
                    Act::Pick(Which::B, "Default/y".into()),
                    Act::Zoom(crate::ui::picture::Wheel {
                        by: 2.0,
                        x: 0.5,
                        y: 0.5,
                    }),
                    Act::Pan(egui::vec2(-0.1, 0.0)),
                ],
            );
            assert_eq!(tab.zoom.zoom, 2.0);
            tab.apply(ctx, cx, vec![Act::ResetZoom]);
            assert_eq!(tab.zoom, Zoom::default());
            tab.apply(
                ctx,
                cx,
                vec![
                    Act::Zoom(crate::ui::picture::Wheel {
                        by: 2.0,
                        x: 0.5,
                        y: 0.5,
                    }),
                    Act::Pan(egui::vec2(-0.1, 0.0)),
                ],
            );
            assert_eq!(
                tab.state.compare,
                raul_ui_model::pages::side_by_side::Compare::Single
            );
            assert_eq!(tab.profiles_open, Some(Which::A), "the menu stays open");
            assert_eq!(tab.state.a.as_deref(), Some("Default/x"));
            assert_eq!(tab.state.b.as_deref(), Some("Default/y"));
            assert!((tab.zoom.zoom - 2.0).abs() < 1e-4);
            assert!(tab.zoom.pan.x < 0.0, "moved");
            // Choosing a place shows it whole; closing the menu and showing both ends it.
            tab.apply(
                ctx,
                cx,
                vec![Act::Place("novac".into()), Act::CloseProfiles],
            );
            assert_eq!(tab.state.place.as_deref(), Some("novac"));
            assert_eq!(tab.zoom, Zoom::default());
            assert_eq!(tab.profiles_open, None);
            tab.apply(ctx, cx, vec![Act::OpenProfiles(Which::B)]);
            tab.apply(
                ctx,
                cx,
                vec![Act::Compare(
                    raul_ui_model::pages::side_by_side::Compare::SideBySide,
                )],
            );
            assert_eq!(tab.profiles_open, None);
            // The log opens and shuts.
            tab.apply(ctx, cx, vec![Act::ToggleLog]);
            assert!(tab.log_open);
            tab.apply(ctx, cx, vec![Act::ToggleLog]);
            assert!(!tab.log_open);
        });
    }

    #[test]
    fn copy_puts_the_failure_on_the_clipboard_and_export_asks_where_to_write_the_log() {
        with_cx(|ctx, cx| {
            let mut tab = PicturesTab::default();
            // No failure: nothing to copy.
            tab.apply(ctx, cx, vec![Act::Copy]);
            assert!(cx.shell.toasts.visible().is_empty());
            tab.error = Some("the game crashed".to_owned());
            let view = tab.error_view().expect("a failure");
            assert_eq!(view.details.as_deref(), Some("the game crashed"));
            assert!(!view.has_log, "this round left no log");
            tab.apply(ctx, cx, vec![Act::Copy, Act::ExportLog]);
            assert_eq!(cx.shell.toasts.visible().len(), 1, "Copy says so");
        });
    }

    #[test]
    fn a_press_that_takes_pictures_without_an_instance_starts_nothing() {
        with_cx(|ctx, cx| {
            let mut tab = PicturesTab::default();
            tab.apply(ctx, cx, vec![Act::Take(None), Act::Cancel]);
            assert!(!tab.busy());
            assert_eq!(tab.error, None);
        });
    }

    #[test]
    fn the_run_clock_counts_whole_seconds_and_never_goes_back() {
        let ctx = egui::Context::default();
        let mut now = 0.0;
        let mut at = |t: f64| {
            now = t;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    time: Some(now),
                    ..egui::RawInput::default()
                },
                |_| {},
            );
            output.textures_delta.clear();
        };
        at(10.0);
        assert_eq!(elapsed_secs(&ctx, 7.4), 2);
        assert_eq!(elapsed_secs(&ctx, 12.0), 0, "a clock that went back");
        at(70.9);
        assert_eq!(elapsed_secs(&ctx, 10.0), 60);
    }

    fn png(dir: &Path, name: &str, w: u32, h: u32) -> PathBuf {
        let file = dir.join(name);
        let rgb = vec![120_u8; (w * h * 3) as usize];
        std::fs::write(&file, raul_cli::scene::write_picture(w, h, &rgb).unwrap()).unwrap();
        file
    }

    /// Runs a frame of the card with the folders `data` names, and only that one frame.
    fn frame(tab: &mut PicturesTab, ctx: &egui::Context, data: &Path) {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            tab.sync(ui.ctx(), Some(data), &["Default".to_owned()]);
        });
        output.textures_delta.clear();
    }

    /// Runs the card's frames until `done`, or gives up at a deadline rather than after a count of frames: a listing
    /// comes back from a thread when the machine gets to it.
    fn frames_until(
        tab: &mut PicturesTab,
        ctx: &egui::Context,
        data: &Path,
        done: &dyn Fn(&PicturesTab) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done(tab) {
            assert!(Instant::now() < deadline, "the listings did not come back");
            frame(tab, ctx, data);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_run_that_ends_while_a_listing_is_on_its_way_is_asked_for_again_after_it() {
        let dir = nvmod_testkit::TempDir::new("pictures-rescan");
        let ctx = egui::Context::default();
        let data = dir.path();
        let scene = data.join("scene").join("Default");
        std::fs::create_dir_all(&scene).unwrap();
        let profiles = vec!["Default".to_owned()];
        // The folders were read, and the listing of the one Profile is on its way.
        let mut tab = PicturesTab::default();
        frame(&mut tab, &ctx, data);
        assert_eq!(tab.reading, vec![scene.clone()], "the first listing");
        // A frame goes by with that listing on its way, before the run ends: the run is newer than the request.
        frame(&mut tab, &ctx, data);
        // The run ends before that listing comes back, and the new set is there to be read.
        let folder = scene
            .join("2024-11-28T100000Z")
            .join("profile")
            .join("pictures");
        std::fs::create_dir_all(&folder).unwrap();
        png(&folder, "novac.png", 4, 4);
        tab.ask();
        frames_until(&mut tab, &ctx, data, &|tab| tab.findings() > 0);
        // The listing asked for before the run ended came back without the set and was not taken: the folders were
        // read again, and that listing is the one the card shows.
        let found = tab.listed(Some(data), &profiles);
        assert_eq!(found.len(), 1, "the set the run wrote is listed");
        assert_eq!(found[0].set.places, vec!["novac".to_owned()]);
        assert_eq!(
            tab.findings(),
            1,
            "one set was read, once the folders were asked for again"
        );
    }
}
