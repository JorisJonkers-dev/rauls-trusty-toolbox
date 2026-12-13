// SPDX-License-Identifier: GPL-3.0-only
//! The location pictures of the Side by side page: the places the engine took pictures of, the sets of every profile
//! and each of their versions, two pictures side by side or one, a zoom and a pan the pictures share.
//!
//! The pictures are the ones the engine stored under raul's data folder (`raul scene run`, see
//! [`raul_ui_service::pictures`]); the Toolbox keeps no copy. Listing the sets and decoding a picture happen on threads of
//! their own, a picture that is not on screen is dropped when the pictures held pass [`BUDGET`], and a missing or damaged
//! file shows what is wrong with it in place of the picture.

use super::{
    COPY_ERROR, COULD_NOT_PICS, EXPORT_DONE, EXPORT_FAILED, EXPORT_FILE, EXPORT_LOG,
    EXPORT_LOG_TITLE, HIDE_LOG, LOG_NONE, LOG_SCROLL, NO_DATA_FOLDER, NO_PICTURES, NO_PLACE_MATCH,
    PIC_BROKEN, PIC_FAILED, PIC_LOADING, PIC_MISSING, PIC_NEW, PIC_NOT_TAKEN, PIC_PICK_A,
    PIC_PICK_B, PIC_SINGLE_NAME, PIC_VERSION_NOW, PIC_ZOOM_HINT, PICS_BUSY_TOAST, PICS_RUNNING,
    PICS_RUNNING_NOTE, PICS_STEP, PLACE_PICK, SEARCH_PLACES, STOPPING_PICS, TAKE_PICTURES,
    TAKE_PICTURES_HOVER, TAKE_PICTURES_NO_INSTANCE, TAKE_PICTURES_OF_THIS, TAKE_PICTURES_OLDER,
    VIEW_LOG,
};
use crate::icons::Icon;
use crate::pages::PageCx;
use crate::pages::mods_test::{CANCEL_RUN, REASON_UNKNOWN, refused_reason, run_panel_of, search};
use crate::pages::settings::Visits;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone, segmented};
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::short_date;
use raul_ui_model::pages::side_by_side::{Compare, State, ZOOMS};
use raul_ui_service::pictures::{
    PictureSet, PicturesRequest, failed_place, list_sets, new_run_folder, parse_result,
    picture_places, run_log, scene_folder, taken_places,
};
use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

/// Bytes of decoded pictures the card holds at most; the ones not on screen go first.
pub const BUDGET: u64 = 96 * 1024 * 1024;

/// How many pictures are decoded at once.
const DECODING: usize = 2;

/// What the threads send back.
enum Msg {
    /// The sets found under a scene folder.
    Sets(PathBuf, Vec<PictureSet>),
    /// A decoded picture, or why it cannot be shown.
    Picture(PathBuf, Result<(u32, u32, Vec<u8>), String>),
}

/// A picture the card holds.
enum Slot {
    /// A thread is on it, or it waits for one.
    Loading,
    /// On screen as a texture of this many bytes.
    Ready(egui::TextureHandle, u64),
    /// It cannot be shown, and why.
    Broken(String),
}

/// Loads sets and pictures on threads and keeps the textures under [`BUDGET`].
pub struct Loader {
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    slots: HashMap<PathBuf, (Slot, u64)>,
    queue: VecDeque<PathBuf>,
    active: usize,
    tick: u64,
    bytes: u64,
    budget: u64,
    /// Let the tests hold a listing on its way, so the card is seen while one is in flight.
    hold: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl std::fmt::Debug for Loader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Loader")
            .field("held", &self.slots.len())
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

impl Default for Loader {
    fn default() -> Self {
        Loader::with_budget(BUDGET)
    }
}

impl Loader {
    /// A loader that holds `budget` bytes of textures.
    pub fn with_budget(budget: u64) -> Loader {
        let (tx, rx) = channel();
        Loader {
            tx,
            rx,
            slots: HashMap::new(),
            queue: VecDeque::new(),
            active: 0,
            tick: 0,
            bytes: 0,
            budget,
            hold: std::sync::Arc::default(),
        }
    }

    /// How many bytes of textures are held.
    #[cfg(test)]
    fn held_bytes(&self) -> u64 {
        self.bytes
    }

    /// Starts listing the sets of `scene` on a thread.
    fn scan(&self, ctx: &egui::Context, scene: &Path) {
        let (tx, ctx, scene) = (self.tx.clone(), ctx.clone(), scene.to_path_buf());
        let hold = std::sync::Arc::clone(&self.hold);
        std::thread::spawn(move || {
            while hold.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            let sets = list_sets(&scene);
            let _ = tx.send(Msg::Sets(scene, sets));
            ctx.request_repaint();
        });
    }

    /// The picture of `file`: asks for it when it is not held, and marks it as used this frame.
    fn get(&mut self, file: &Path) -> &Slot {
        let tick = self.tick;
        if !self.slots.contains_key(file) {
            self.slots.insert(file.to_path_buf(), (Slot::Loading, tick));
            self.queue.push_back(file.to_path_buf());
        }
        let entry = self.slots.get_mut(file).expect("it was just inserted");
        entry.1 = tick;
        &entry.0
    }

    /// Takes what the threads sent, starts the next decodes and drops pictures over the budget. Returns the listings that came
    /// back, each with its scene folder.
    fn pump(&mut self, ctx: &egui::Context) -> Vec<(PathBuf, Vec<PictureSet>)> {
        self.tick += 1;
        let mut sets = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Sets(scene, found) => sets.push((scene, found)),
                Msg::Picture(file, result) => {
                    self.active = self.active.saturating_sub(1);
                    let Some(entry) = self.slots.get_mut(&file) else {
                        continue;
                    };
                    entry.0 = match result {
                        Ok((w, h, rgb)) => {
                            let image = egui::ColorImage::from_rgb([w as usize, h as usize], &rgb);
                            let texture = ctx.load_texture(
                                file.display().to_string(),
                                image,
                                egui::TextureOptions::LINEAR,
                            );
                            let bytes = u64::from(w) * u64::from(h) * 4;
                            self.bytes += bytes;
                            Slot::Ready(texture, bytes)
                        }
                        Err(why) => Slot::Broken(why),
                    };
                }
            }
        }
        self.evict();
        while self.active < DECODING {
            let Some(file) = self.queue.pop_front() else {
                break;
            };
            if !self.slots.contains_key(&file) {
                continue;
            }
            self.active += 1;
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let result =
                    raul_cli::scene::read_picture(&file).map(|p| (p.width, p.height, p.bytes));
                let _ = tx.send(Msg::Picture(file, result));
                ctx.request_repaint();
            });
        }
        sets
    }

    /// Drops the pictures not used this frame, the one least recently used first, until the rest fit the budget.
    fn evict(&mut self) {
        while self.bytes > self.budget {
            let oldest = self
                .slots
                .iter()
                .filter(|(_, (slot, used))| matches!(slot, Slot::Ready(..)) && *used < self.tick)
                .min_by_key(|(_, (_, used))| *used)
                .map(|(file, _)| file.clone());
            let Some(file) = oldest else {
                break;
            };
            if let Some((Slot::Ready(_, bytes), _)) = self.slots.remove(&file) {
                self.bytes -= bytes;
            }
        }
    }
}

/// "goodsprings" as "Goodsprings", "strip-skyline-from-south" as "Strip skyline from south".
pub fn place_name(id: &str) -> String {
    let spaced = id.replace(['-', '_'], " ");
    let mut chars = spaced.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

/// One set of pictures as the card lists it: its key among all profiles, the profile it was taken for, and the set.
#[derive(Debug, Clone)]
pub struct Listed {
    /// Names the set among all profiles: `<profile>/<set id>`.
    pub key: String,
    /// The profile the engine took it for.
    pub profile: String,
    /// The set as the engine stored it.
    pub set: PictureSet,
}

/// The place the card shows before any picture is taken: the first the engine visits.
const EMPTY_PLACE: &str = "goodsprings";

/// How far a run of pictures has got, once it has taken a picture: the share of the places that have one, and the step
/// line naming the place being taken (the first one without a picture) and its number. `None` while no picture is there.
fn run_progress(places: &[String], taken: &[String]) -> Option<(f32, String)> {
    let done = places.iter().filter(|p| taken.contains(p)).count();
    if done == 0 || places.is_empty() {
        return None;
    }
    let next = places
        .iter()
        .find(|p| !taken.contains(p))
        .unwrap_or(&places[places.len() - 1]);
    #[allow(clippy::cast_precision_loss)]
    let fraction = done as f32 / places.len() as f32;
    let step = PICS_STEP
        .replace("{place}", &place_name(next))
        .replace("{n}", &(done + 1).min(places.len()).to_string())
        .replace("{total}", &places.len().to_string());
    Some((fraction, step))
}

/// What the dialog of Export log is asked for, to take its answer.
const EXPORT_TAG: &str = "pictures.export-log";
/// The most lines of the log the card shows: the end of it, where the failure is.
const LOG_LINES: usize = 600;

/// The last `n` lines of `text`.
fn tail_lines(text: &str, n: usize) -> &str {
    let mut at = text.len();
    for _ in 0..n {
        match text[..at].rfind('\n') {
            Some(i) if i > 0 => at = i,
            _ => return text,
        }
    }
    &text[at + 1..]
}

/// The height the caption above a picture takes, and the room the card keeps under the pictures.
const CAPTION_ROOM: f32 = 44.0;
/// The shortest a picture is drawn, however little room the window leaves: the page scrolls then.
const MIN_FRAME: f32 = 160.0;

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
    job: Option<JobId>,
    started: Option<Instant>,
    /// Counts the runs this card has started: the clock of a run is its own, whatever the card shows around it.
    run_serial: u64,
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

/// The place names of every set, sorted.
fn places_of(listed: &[Listed]) -> Vec<String> {
    let mut all: Vec<String> = listed
        .iter()
        .flat_map(|l| {
            l.set
                .places
                .iter()
                .cloned()
                .chain(l.set.failed.iter().map(|(place, _)| place.clone()))
        })
        .collect();
    all.sort();
    all.dedup();
    all
}

/// "28 Nov · profile": how a set is named in the pickers.
fn set_name(set: &PictureSet) -> String {
    format!("{} · {}", short_date(set.taken_at), set.variant)
}

/// What a press in a frame asks a run for: the frame's own Profile, which the pickers above it may have set to a set of a
/// Profile other than the active one, and only while the frame shows the set the Profile is on now, because the engine
/// takes the pictures of the Profile as it is, not of a version it was.
fn asked(entry: &Listed, newest: bool, clicked: bool) -> Option<String> {
    (clicked && newest).then(|| entry.profile.clone())
}

/// Whether `entry` is the set of its Profile the engine would take again: the newest of that Profile, since a run writes
/// the Profile as it is now.
fn is_newest(entry: &Listed, listed: &[Listed]) -> bool {
    listed
        .iter()
        .filter(|l| l.profile == entry.profile)
        .max_by(|a, b| {
            a.set
                .taken_at
                .cmp(&b.set.taken_at)
                .then_with(|| a.set.id.cmp(&b.set.id))
        })
        .is_some_and(|newest| newest.key == entry.key)
}

/// The room from the cursor to the end of the page's viewport. It comes from the shell's viewport, which does not move
/// with the scroll, so the holder never grows the content that it is measured against.
fn page_room(ui: &egui::Ui) -> f32 {
    crate::layout::page_room_from(ui.ctx(), ui.cursor().top())
        .unwrap_or_else(|| ui.clip_rect().bottom() - ui.cursor().top())
}

/// The holder of a picture: the whole width and the whole room left, whatever is in it.
fn holder(width: f32, room: f32) -> egui::Vec2 {
    egui::vec2(width, room.max(MIN_FRAME))
}

/// The rect of a picture of `aspect` (height over width), as large as fits and centred in its `holder`.
fn centred_in(holder: egui::Rect, aspect: f32) -> egui::Rect {
    egui::Rect::from_center_size(
        holder.center(),
        fit(holder.width(), aspect, holder.height()),
    )
}

/// The size of a picture of `aspect` (height over width) in a frame `width` wide and `room` high at most: it keeps its
/// shape, and gives up width when the window has no room for its full height.
fn fit(width: f32, aspect: f32, room: f32) -> egui::Vec2 {
    let h = (width * aspect).min(room.max(MIN_FRAME));
    let w = (h / aspect).min(width);
    egui::vec2(w, w * aspect)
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
    fn sync(&mut self, ui: &egui::Ui, data: Option<&Path>, profiles: &[String]) {
        self.frame += 1;
        let scenes: Vec<PathBuf> = data.map_or_else(Vec::new, |d| {
            profiles.iter().map(|p| scene_folder(d, p)).collect()
        });
        if self.scenes != scenes {
            self.found.retain(|scene, _| scenes.contains(scene));
            self.scenes = scenes;
            self.ask();
        }
        for (scene, sets) in self.loader.pump(ui.ctx()) {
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
                self.loader.scan(ui.ctx(), scene);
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
            super::super::settings::failure_of,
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
    fn take(&mut self, ui: &egui::Ui, cx: &mut PageCx<'_>, profile: &str, instance: &str) {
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
                self.started = Some(Instant::now());
                self.run_serial += 1;
                self.stopping = false;
                self.taken_for = Some(profile.to_owned());
                self.error = None;
                ui.ctx().request_repaint();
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

    /// The page's button: Take pictures for the active profile, or Cancel while a run goes.
    pub fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.job.is_some() {
            if widgets::bar_button(ui, true, ButtonKind::Ghost, None, CANCEL_RUN).clicked() {
                self.cancel(cx);
            }
            return;
        }
        let data = cx.jobs.data_folder();
        let instance = cx.shell.instance.clone();
        let profile = cx.shell.active_profile.clone();
        let busy = crate::pages::mods_test::game_busy(cx.jobs, cx.shell);
        let can = data.is_some() && instance.is_some() && busy.is_none();
        let hover = if data.is_none() {
            NO_DATA_FOLDER
        } else if instance.is_none() {
            TAKE_PICTURES_NO_INSTANCE
        } else {
            busy.unwrap_or(TAKE_PICTURES_HOVER)
        };
        let button = widgets::bar_button(
            ui,
            can,
            ButtonKind::Primary,
            Some(Icon::Camera),
            TAKE_PICTURES,
        );
        let clicked = button.clicked();
        button
            .on_hover_text(TAKE_PICTURES_HOVER)
            .on_disabled_hover_text(hover);
        if let (true, Some(instance)) = (clicked, instance) {
            self.take(ui, cx, &profile, &instance);
        }
    }

    /// Draws the card: the search and the place, the side by side or single choice and the zoom, then the pictures, or
    /// the run that takes them.
    pub fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let data = cx.jobs.data_folder();
        let profiles = cx.shell.profile_names.clone();
        let instance = cx.shell.instance.clone();
        // Shown again after another page: the folders may have changed while the card was away.
        if self.visits.returned(ui.ctx()) {
            self.ask();
        }
        self.sync(ui, data.as_deref(), &profiles);
        let listed = self.listed(data.as_deref(), &profiles);
        self.count = listed.len();
        let keys: Vec<String> = listed.iter().map(|l| l.key.clone()).collect();
        let places = places_of(&listed);
        self.state.settle_place(&places);
        // The frames choose their sets once every folder has answered. A listing still on its way may hold a newer
        // set, and which folder answers first differs from run to run: a choice made on a part of the sets would stay.
        if !self.stale {
            self.state.settle_sets(&keys);
        }
        if let Some(why) = self.error.clone() {
            // A press refused because a run is already going says that, once: the headline says the rest.
            if why == PICS_BUSY_TOAST {
                widgets::row_frame(ui, false, |ui| {
                    widgets::status_text(ui, Tone::Err, &why);
                });
            } else {
                self.failure_card(ui, cx, t, &why);
            }
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
        }
        self.take_export(cx);
        if self.job.is_some() {
            let secs = self.started.map_or(0, |at| at.elapsed().as_secs());
            let taken = self.run_out.as_deref().map_or_else(Vec::new, taken_places);
            // Before the first picture the run is starting the game: the bar has no length yet. From the first one it
            // counts the pictures taken out of all of them, and the step says which place is next.
            let (stage, fraction) = match run_progress(&picture_places(), &taken) {
                Some((fraction, step)) => (step, Some(fraction)),
                None => (PICS_RUNNING.to_owned(), None),
            };
            run_panel_of(
                ui,
                t,
                &stage,
                &PICS_RUNNING_NOTE.replace("{s}", &secs.to_string()),
                fraction,
                Some(self.run_serial),
            );
            return;
        }
        let can_take = data.is_some()
            && instance.is_some()
            && crate::pages::mods_test::game_busy(cx.jobs, cx.shell).is_none();
        let active = cx.shell.active_profile.clone();
        let take = self.browser(ui, t, &listed, (&profiles, &active), &places, can_take);
        // The frame that asked carries its own profile: the active one is not always the one on screen.
        if let (Some(profile), Some(instance)) = (take, instance) {
            self.take(ui, cx, &profile, &instance);
        }
    }

    /// The text of the failure as the card says it: the headline, the engine's reason and the place the round failed at.
    fn failure_text(&mut self, why: &str) -> String {
        if self.log_text.is_none() {
            self.log_text = self
                .failed_out
                .as_deref()
                .and_then(run_log)
                .and_then(|log| std::fs::read_to_string(log).ok());
        }
        let mut text = format!("{COULD_NOT_PICS}\n{why}");
        if let Some((place, said)) = self.log_text.as_deref().and_then(failed_place) {
            let _ = write!(text, "\n{}: {said}", place_name(&place));
        }
        text
    }

    /// The card of a round that did not end well: its words as text to select, Copy, and the log of the round to
    /// view and to export. The pictures the round took are below, with the places that failed marked.
    fn failure_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, why: &str) {
        let text = self.failure_text(why);
        let has_log = self.log_text.is_some();
        widgets::row_frame(ui, false, |ui| {
            let mut shown: &str = &text;
            let out = egui::TextEdit::multiline(&mut shown)
                .id_salt("pictures-failure-text")
                .frame(egui::Frame::NONE)
                .text_color(t.err.color())
                .desired_width(f32::INFINITY)
                .desired_rows(1)
                .show(ui);
            out.response.widget_info(|| {
                let mut info = egui::WidgetInfo::text_edit(true, "", &text, "");
                info.label = Some(COULD_NOT_PICS.to_owned());
                info
            });
            ui.horizontal(|ui| {
                if widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Copy), COPY_ERROR)
                    .clicked()
                {
                    ui.ctx().copy_text(text.clone());
                    cx.shell.toast(COPY_ERROR);
                }
                if has_log {
                    let label = if self.log_open { HIDE_LOG } else { VIEW_LOG };
                    if widgets::button_icon(ui, ButtonKind::Ghost, None, label).clicked() {
                        self.log_open = !self.log_open;
                    }
                    if widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Dl), EXPORT_LOG)
                        .clicked()
                    {
                        let start = Some(raul_ui_model::pages::ttw::default_downloads(
                            cx.shell.home.as_deref(),
                        ));
                        let ask = crate::picker::Ask::save(
                            EXPORT_LOG_TITLE,
                            EXPORT_FILE,
                            &["txt"],
                            start,
                        );
                        cx.shell.picker.ask(EXPORT_TAG, ask, Some(ui.ctx().clone()));
                    }
                }
            });
            if let (true, Some(log)) = (self.log_open, self.log_text.as_deref()) {
                let mut shown: &str = tail_lines(log, LOG_LINES);
                egui::ScrollArea::vertical()
                    .id_salt("pictures-failure-log")
                    .max_height(220.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let out = egui::TextEdit::multiline(&mut shown)
                            .id_salt("pictures-failure-log-text")
                            .font(egui::TextStyle::Monospace)
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .desired_rows(1)
                            .show(ui);
                        out.response.widget_info(|| {
                            let mut info = egui::WidgetInfo::text_edit(true, "", shown, "");
                            info.label = Some(LOG_SCROLL.to_owned());
                            info
                        });
                    });
            }
        });
        if !has_log && self.failed_out.is_some() {
            ui.label(RichText::new(LOG_NONE).color(t.muted.color()));
        }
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

    /// The place menu and the controls, then the pictures. Returns the profile of the frame that asked for a run.
    fn browser(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        listed: &[Listed],
        (profiles, active): (&[String], &str),
        places: &[String],
        can_take: bool,
    ) -> Option<String> {
        // Before the first run the card still has its whole layout, with a place to stand in for the ones to come.
        let empty = listed.is_empty();
        let stand_in = [EMPTY_PLACE.to_owned()];
        let places = if empty { &stand_in[..] } else { places };
        let shown: Vec<String> = self
            .state
            .places_shown(places)
            .into_iter()
            .cloned()
            .collect();
        let current = self
            .state
            .place
            .as_deref()
            .or(empty.then_some(EMPTY_PLACE))
            .map_or_else(String::new, place_name);
        let mut chosen: Option<String> = None;
        search::bar(ui, t, &mut self.state.query, SEARCH_PLACES, 200.0, |ui| {
            let menu = egui::ComboBox::from_id_salt("side-by-side-place")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    if shown.is_empty() {
                        ui.label(RichText::new(NO_PLACE_MATCH).color(t.muted.color()));
                    }
                    for place in &shown {
                        let on = self.state.place.as_ref() == Some(place);
                        if ui.selectable_label(on, place_name(place)).clicked() {
                            chosen = Some(place.clone());
                        }
                    }
                });
            menu.response.accessible_name(PLACE_PICK);
            let labels: Vec<String> = Compare::ALL.iter().map(|c| c.label().to_owned()).collect();
            let at = Compare::ALL
                .iter()
                .position(|c| *c == self.state.compare)
                .unwrap_or(0);
            if let Some(i) = segmented(ui, &labels, at) {
                self.state.compare = Compare::ALL[i];
            }
            let zooms: Vec<String> = ZOOMS.iter().map(|z| format!("{z:.0}x")).collect();
            if let Some(i) = segmented(ui, &zooms, self.state.view.button().unwrap_or(usize::MAX)) {
                self.state.view.set_button(i);
            }
        });
        if let Some(place) = chosen {
            self.state.choose_place(&place);
        }
        ui.add_space(crate::layout::SECTION_HEADER_GAP);
        let place = self
            .state
            .place
            .clone()
            .or_else(|| empty.then(|| EMPTY_PLACE.to_owned()))?;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(place_name(&place)).strong());
            ui.label(RichText::new(PIC_ZOOM_HINT).color(t.muted.color()));
        });
        ui.add_space(crate::layout::SECTION_HEADER_GAP);
        if empty {
            Self::placeholders(ui, t, active, &place);
            return None;
        }
        self.pictures(ui, t, listed, profiles, &place, can_take)
    }

    /// The tiles where the pictures will be, before any is taken: laid out as the pictures are, each with its caption and
    /// the words that say which place and which version it will show and that none has been taken.
    fn placeholders(ui: &mut egui::Ui, t: &Tokens, profile: &str, place: &str) {
        // The first run makes one set, which the card shows alone: the one tile is as wide as that picture will be.
        let gap = crate::layout::CARD_GAP;
        let width = ui.available_width();
        let room = (page_room(ui) - CAPTION_ROOM).max(MIN_FRAME);
        // The holder takes the whole room left, as it does with a picture in it.
        let size = holder(width, room - ui.spacing().item_spacing.y);
        let letters: &[char] = &['B'];
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for which in letters {
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(width);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(which.to_string()).strong());
                            let menu =
                                egui::ComboBox::from_id_salt(("side-by-side-profile", which))
                                    .selected_text(profile)
                                    .show_ui(ui, |ui| {
                                        let _ = ui.selectable_label(true, profile);
                                    });
                            menu.response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::Role::ComboBox,
                                    true,
                                    "Profile of the picture",
                                )
                            });
                            let menu =
                                egui::ComboBox::from_id_salt(("side-by-side-version", which))
                                    .selected_text(PIC_VERSION_NOW)
                                    .show_ui(ui, |ui| {
                                        let _ = ui.selectable_label(true, PIC_VERSION_NOW);
                                    });
                            // Not the name of a picture's menu: no picture is there to choose a version of yet.
                            menu.response.accessible_name(PIC_VERSION_NOW);
                        });
                        let said = PIC_NOT_TAKEN
                            .replace("{place}", &place_name(place))
                            .replace("{profile}", profile)
                            .replace("{version}", PIC_VERSION_NOW);
                        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Image, true, &said)
                        });
                        ui.painter()
                            .rect_filled(rect, widgets::sizes::ROW_RADIUS, t.sunk.color());
                        let mut inner = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(rect.shrink(12.0))
                                .layout(egui::Layout::top_down(egui::Align::Center)),
                        );
                        inner.add_space(centred_top(rect.height(), 72.0));
                        inner.label(RichText::new(NO_PICTURES).strong());
                        inner.add(
                            egui::Label::new(RichText::new(&said).color(t.muted.color())).wrap(),
                        );
                    },
                );
            }
        });
    }

    /// The picture of the place from set A and from set B (or from B alone). Returns the profile of the frame that asked
    /// for a run.
    #[allow(clippy::too_many_arguments)]
    fn pictures(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        listed: &[Listed],
        profiles: &[String],
        place: &str,
        can_take: bool,
    ) -> Option<String> {
        let both = self.state.compare == Compare::SideBySide && self.state.a.is_some();
        let gap = crate::layout::CARD_GAP;
        let width = if both {
            (ui.available_width() - gap) / 2.0
        } else {
            ui.available_width()
        };
        // The pictures take the rest of the window's height, so the page shows them whole without scrolling.
        let room = (page_room(ui) - CAPTION_ROOM).max(MIN_FRAME);
        let mut picks: Vec<(char, Option<String>)> = Vec::new();
        if both {
            picks.push(('A', self.state.a.clone()));
        }
        picks.push(('B', self.state.b.clone()));
        let mut changed: Vec<(char, String)> = Vec::new();
        let mut take: Option<String> = None;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (which, key) in &picks {
                let Some(entry) = key
                    .as_ref()
                    .and_then(|key| listed.iter().find(|l| &l.key == key))
                else {
                    continue;
                };
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(width);
                        if let Some(profile) = self.one(
                            ui,
                            t,
                            (*which, entry),
                            place,
                            (width, room),
                            (listed, profiles, can_take),
                            &mut changed,
                        ) {
                            take = Some(profile);
                        }
                    },
                );
            }
        });
        for (which, key) in changed {
            if which == 'A' {
                self.state.a = Some(key);
            } else {
                self.state.b = Some(key);
            }
        }
        take
    }

    /// One picture with its caption (the letter, the profile and the version) above it; returns the frame's profile when
    /// it asked for a run to take the picture it lacks, and only while the frame shows the set the Profile is on now.
    #[allow(clippy::too_many_lines, clippy::too_many_arguments)]
    fn one(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        (which, entry): (char, &Listed),
        place: &str,
        (width, room): (f32, f32),
        (listed, profiles, can_take): (&[Listed], &[String], bool),
        changed: &mut Vec<(char, String)>,
    ) -> Option<String> {
        let set = &entry.set;
        let single = self.state.compare == Compare::Single;
        // With one tile the letter would be a stray mark: it names a picture only where two are shown.
        let lone = single || self.state.a.is_none();
        ui.horizontal(|ui| {
            if !lone {
                ui.label(RichText::new(which.to_string()).strong());
            }
            let profile_menu = egui::ComboBox::from_id_salt(("side-by-side-profile", which))
                .selected_text(entry.profile.as_str())
                .show_ui(ui, |ui| {
                    for name in profiles {
                        let Some(newest) = listed.iter().rev().find(|l| &l.profile == name) else {
                            continue;
                        };
                        if ui
                            .selectable_label(*name == entry.profile, name.as_str())
                            .clicked()
                            && *name != entry.profile
                        {
                            changed.push((which, newest.key.clone()));
                        }
                    }
                });
            profile_menu.response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Profile of the picture")
            });
            let version_menu = egui::ComboBox::from_id_salt(("side-by-side-version", which))
                .selected_text(set_name(set))
                .show_ui(ui, |ui| {
                    for l in listed.iter().rev().filter(|l| l.profile == entry.profile) {
                        if ui
                            .selectable_label(l.key == entry.key, set_name(&l.set))
                            .clicked()
                            && l.key != entry.key
                        {
                            changed.push((which, l.key.clone()));
                        }
                    }
                });
            version_menu.response.accessible_name(if which == 'A' {
                PIC_PICK_A
            } else {
                PIC_PICK_B
            });
        });
        let file = set.file_of(place);
        let has = set.places.iter().any(|p| p == place);
        let aspect = match self.loader.get(&file) {
            Slot::Ready(texture, _) if has => {
                let s = texture.size_vec2();
                (s.y / s.x.max(1.0)).clamp(0.2, 2.0)
            }
            _ => 9.0 / 16.0,
        };
        let size = holder(width, room - ui.spacing().item_spacing.y);
        let name = if single {
            PIC_SINGLE_NAME.to_owned()
        } else {
            format!("Picture {which}")
        };
        // What the picture is, for assistive technology: where it is from, how it is zoomed, and what is wrong with it.
        let mut label = format!("{name}, {}, {}", place_name(place), set_name(set));
        if self.state.view.zoom > 1.0 {
            let _ = write!(label, ", zoom {:.0}x", self.state.view.zoom);
        }
        if self.state.view.pan != (0.0, 0.0) {
            label.push_str(", moved");
        }
        if has {
            match self.loader.get(&file) {
                Slot::Loading => label.push_str(", loading"),
                Slot::Broken(why) => {
                    let _ = write!(label, ", cannot be shown: {}", short_why(why));
                }
                Slot::Ready(..) => {}
            }
        } else {
            label.push_str(", no picture of this place in this set");
        }
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));
        ui.painter()
            .rect_filled(rect, widgets::sizes::ROW_RADIUS, t.sunk.color());
        let painter = ui.painter_at(rect);
        let view = self.state.view;
        let mut take: Option<String> = None;
        if has {
            match self.loader.get(&file) {
                Slot::Loading => {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        PIC_LOADING,
                        egui::FontId::proportional(14.0),
                        t.muted.color(),
                    );
                }
                Slot::Broken(why) => {
                    // Wrapped in the frame, so a long reason stays in view.
                    let mut inner = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(rect.shrink(12.0))
                            .layout(egui::Layout::top_down(egui::Align::Center)),
                    );
                    inner.add_space(centred_top(rect.height(), 48.0));
                    inner.add(
                        egui::Label::new(
                            RichText::new(PIC_BROKEN.replace("{why}", &short_why(why)))
                                .color(t.err.color()),
                        )
                        .wrap(),
                    );
                }
                Slot::Ready(texture, _) => {
                    let u0 = 0.5 - 0.5 / view.zoom - view.pan.0 / view.zoom;
                    let v0 = 0.5 - 0.5 / view.zoom - view.pan.1 / view.zoom;
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(u0, v0),
                        egui::pos2(u0 + 1.0 / view.zoom, v0 + 1.0 / view.zoom),
                    );
                    painter.image(
                        texture.id(),
                        centred_in(rect, aspect),
                        uv,
                        egui::Color32::WHITE,
                    );
                }
            }
        } else {
            // The words and the button that makes the picture, one under the other in the middle of the frame.
            let mut inner = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect.shrink(12.0))
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            inner.add_space(centred_top(rect.height(), 80.0));
            let failed = set.failed.iter().find(|(p, _)| p == place);
            match failed {
                Some((_, why)) => inner.label(
                    RichText::new(
                        PIC_FAILED
                            .replace("{place}", &place_name(place))
                            .replace("{why}", why),
                    )
                    .color(t.err.color()),
                ),
                None => inner.label(
                    RichText::new(PIC_MISSING.replace("{place}", &place_name(place)))
                        .color(t.muted.color()),
                ),
            };
            if can_take && failed.is_none() {
                inner.add_space(8.0);
                // The Profile as it is now is what a run photographs: an older version cannot be asked for, so the
                // button is drawn dimmed and says why.
                let newest = is_newest(entry, listed);
                let button = inner.add_enabled_ui(newest, |ui| {
                    widgets::button_icon(
                        ui,
                        ButtonKind::Ghost,
                        Some(Icon::Camera),
                        TAKE_PICTURES_OF_THIS,
                    )
                });
                let clicked = button.inner.clicked();
                // The hover belongs to the dimmed button itself: the card around it is enabled, so a hover on the
                // card would never show.
                button.response.on_disabled_hover_text(TAKE_PICTURES_OLDER);
                take = asked(entry, newest, clicked);
            }
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                widgets::sizes::ROW_RADIUS,
                egui::Stroke::new(2.0, t.accent.color()),
                egui::StrokeKind::Inside,
            );
        }
        self.gestures(ui, &response, rect);
        take
    }

    /// The wheel zooms, a drag pans, a double-click resets, and with the keyboard the arrows pan and the plus and minus zoom.
    fn gestures(&mut self, ui: &mut egui::Ui, response: &egui::Response, rect: egui::Rect) {
        if response.hovered() {
            // One turn of the wheel is one step: the raw delta, not the smoothed one that spreads it over frames.
            let scroll: f32 = ui.input(|i| {
                i.events
                    .iter()
                    .map(|e| match e {
                        egui::Event::MouseWheel { delta, .. } => delta.y,
                        _ => 0.0,
                    })
                    .sum()
            });
            if scroll != 0.0 {
                self.state.view.wheel(scroll);
                ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
            }
        }
        if response.dragged() {
            let d = response.drag_delta();
            self.state
                .view
                .pan_by(d.x / rect.width().max(1.0), d.y / rect.height().max(1.0));
        }
        if response.double_clicked() {
            self.state.view.reset();
        }
        if response.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..egui::EventFilter::default()
                    },
                );
            });
            let (zoom_in, zoom_out, reset, dx, dy) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                    i.key_pressed(egui::Key::Num0),
                    f32::from(i.key_pressed(egui::Key::ArrowRight))
                        - f32::from(i.key_pressed(egui::Key::ArrowLeft)),
                    f32::from(i.key_pressed(egui::Key::ArrowDown))
                        - f32::from(i.key_pressed(egui::Key::ArrowUp)),
                )
            });
            if zoom_in {
                self.state.view.step(true);
            }
            if zoom_out {
                self.state.view.step(false);
            }
            if reset {
                self.state.view.reset();
            }
            if dx != 0.0 || dy != 0.0 {
                // An arrow moves the picture the way the key points: the view goes that way over the picture.
                self.state.view.pan_by(-dx * 0.1, -dy * 0.1);
            }
        }
    }
}

/// The space above a block `block` high that centres it in a frame `frame` high.
fn centred_top(frame: f32, block: f32) -> f32 {
    ((frame - block) / 2.0).max(0.0)
}

/// The first line of a reason, short enough for the place of a picture.
fn short_why(why: &str) -> String {
    let line = why.lines().next().unwrap_or(why);
    let name = line.rsplit('/').next().unwrap_or(line);
    name.chars().take(90).collect()
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    #[test]
    fn the_bar_counts_the_pictures_taken_out_of_all_of_them_from_the_first_one() {
        let places: Vec<String> = ["goodsprings", "novac", "strip", "dam"]
            .iter()
            .map(|p| (*p).to_owned())
            .collect();
        let taken = |n: usize| places[..n].to_vec();
        assert_eq!(run_progress(&places, &taken(0)), None, "starting the game");
        assert_eq!(
            run_progress(&places, &taken(1)),
            Some((0.25, "Taking pictures: Novac (2 of 4)".to_owned()))
        );
        assert_eq!(
            run_progress(&places, &taken(3)),
            Some((0.75, "Taking pictures: Dam (4 of 4)".to_owned()))
        );
        let (fraction, step) = run_progress(&places, &taken(4)).unwrap();
        assert!((fraction - 1.0).abs() < f32::EPSILON);
        assert_eq!(step, "Taking pictures: Dam (4 of 4)");
        // A picture that is not of a place of the run does not count.
        assert_eq!(run_progress(&places, &["other".to_owned()]), None);
    }

    #[test]
    fn a_place_id_reads_as_words() {
        assert_eq!(place_name("goodsprings"), "Goodsprings");
        assert_eq!(
            place_name("strip-skyline-from-south"),
            "Strip skyline from south"
        );
        assert_eq!(place_name(""), "");
        assert_eq!(set_name_for(1_732_752_000, "profile"), "28 Nov · profile");
    }

    fn set_name_for(at: u64, variant: &str) -> String {
        set_name(&PictureSet {
            id: "x".into(),
            taken_at: at,
            variant: variant.into(),
            folder: PathBuf::new(),
            places: vec![],
            failed: vec![],
            log: None,
        })
    }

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
            tab.take(ui, &mut cx, "Default", "/an/instance");
        });
        output.textures_delta.clear();
        assert_eq!(
            tab.error.as_deref(),
            Some(NO_DATA_FOLDER),
            "a press that starts nothing says why"
        );
    }

    fn listed(key: &str, profile: &str, taken_at: u64) -> Listed {
        Listed {
            key: key.into(),
            profile: profile.into(),
            set: PictureSet {
                id: key.into(),
                taken_at,
                variant: "profile".into(),
                folder: PathBuf::new(),
                places: vec![],
                failed: vec![],
                log: None,
            },
        }
    }

    #[test]
    fn a_frame_takes_pictures_for_the_profile_it_shows_and_only_of_its_newest_set() {
        let older = listed("Other/x", "Other", 1);
        let newest = listed("Other/y", "Other", 2);
        let all = vec![older.clone(), newest.clone()];
        assert_eq!(asked(&newest, true, true), Some("Other".to_owned()));
        assert_eq!(asked(&newest, true, false), None);
        // An older version of the Profile: the engine photographs the Profile as it is now, so this asks for nothing.
        assert_eq!(asked(&older, false, true), None);
        assert!(is_newest(&newest, &all));
        assert!(!is_newest(&older, &all));
        // Each Profile has a newest of its own.
        let default = listed("Default/z", "Default", 0);
        let both = vec![default.clone(), older.clone(), newest.clone()];
        assert!(is_newest(&default, &both), "Default's newest is its own");
    }

    #[test]
    fn a_reason_is_cut_to_the_file_name_and_a_line() {
        assert_eq!(
            short_why("/a/b/novac.png: not a PNG\nmore"),
            "novac.png: not a PNG"
        );
        assert_eq!(short_why(&"x".repeat(200)).len(), 90);
    }

    fn png(dir: &Path, name: &str, w: u32, h: u32) -> PathBuf {
        let file = dir.join(name);
        let rgb = vec![120_u8; (w * h * 3) as usize];
        std::fs::write(&file, raul_cli::scene::write_picture(w, h, &rgb).unwrap()).unwrap();
        file
    }

    fn wait_for(loader: &mut Loader, ctx: &egui::Context, files: &[&Path]) {
        for _ in 0..400 {
            loader.pump(ctx);
            if files
                .iter()
                .all(|f| !matches!(loader.get(f), Slot::Loading))
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the pictures did not load");
    }

    #[test]
    fn pictures_load_on_threads_and_the_ones_off_screen_go_when_the_budget_is_passed() {
        let dir = nvmod_testkit::TempDir::new("pictures-loader");
        let ctx = egui::Context::default();
        let a = png(dir.path(), "a.png", 100, 50);
        let b = png(dir.path(), "b.png", 100, 50);
        let c = png(dir.path(), "c.png", 100, 50);
        // Each picture is 20 000 bytes; the budget holds two.
        let mut loader = Loader::with_budget(45_000);
        assert!(matches!(loader.get(&a), Slot::Loading));
        loader.get(&b);
        wait_for(&mut loader, &ctx, &[&a, &b]);
        assert_eq!(loader.held_bytes(), 40_000);
        // `b` is looked at again, so it is the more recently used of the two.
        loader.pump(&ctx);
        loader.get(&b);
        loader.get(&c);
        wait_for(&mut loader, &ctx, &[&c]);
        // `c` came over the budget: `a` is the one not used since, and goes.
        loader.get(&b);
        loader.pump(&ctx);
        assert_eq!(loader.held_bytes(), 40_000, "one went to make room");
        assert!(matches!(loader.get(&b), Slot::Ready(..)));
        assert!(matches!(loader.get(&c), Slot::Ready(..)));
        assert!(
            matches!(loader.get(&a), Slot::Loading),
            "a is asked for again"
        );
    }

    #[test]
    fn a_missing_or_damaged_picture_is_broken_with_a_reason_and_holds_no_memory() {
        let dir = nvmod_testkit::TempDir::new("pictures-broken");
        let ctx = egui::Context::default();
        let missing = dir.path().join("none.png");
        let damaged = dir.path().join("damaged.png");
        std::fs::write(&damaged, b"\x89PNG\r\n\x1a\ntruncated").unwrap();
        let mut loader = Loader::default();
        loader.get(&missing);
        loader.get(&damaged);
        wait_for(&mut loader, &ctx, &[&missing, &damaged]);
        assert!(matches!(loader.get(&missing), Slot::Broken(w) if w.contains("none.png")));
        assert!(matches!(loader.get(&damaged), Slot::Broken(_)));
        assert_eq!(loader.held_bytes(), 0);
    }

    #[test]
    fn the_sets_are_listed_on_a_thread_and_come_back_with_their_folder() {
        let dir = nvmod_testkit::TempDir::new("pictures-scan");
        let ctx = egui::Context::default();
        let scene = dir.path().join("scene").join("Default");
        let folder = scene
            .join("2024-11-27T100000Z")
            .join("profile")
            .join("pictures");
        std::fs::create_dir_all(&folder).unwrap();
        png(&folder, "novac.png", 4, 4);
        let mut loader = Loader::default();
        loader.scan(&ctx, &scene);
        let mut found = Vec::new();
        for _ in 0..400 {
            found = loader.pump(&ctx);
            if !found.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let (from, sets) = found.into_iter().next().expect("the listing came back");
        assert_eq!(from, scene);
        assert_eq!(sets.len(), 1);
    }

    /// Runs a frame of the card with the folders `data` names, and only that one frame.
    fn frame(tab: &mut PicturesTab, ctx: &egui::Context, data: &Path) {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            tab.sync(ui, Some(data), &["Default".to_owned()]);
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
