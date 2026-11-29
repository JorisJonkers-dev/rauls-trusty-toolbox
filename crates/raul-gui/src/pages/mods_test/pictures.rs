// SPDX-License-Identifier: GPL-3.0-only
//! The location pictures card of the Test tab: the places the engine took pictures of, side by side or single, two sets
//! chosen to compare, and a zoom and a pan the pictures share.
//!
//! The pictures are the ones the engine stored under raul's data folder (`raul scene run`, see
//! [`raul_ui_service::pictures`]); the Toolbox keeps no copy. Listing the sets and decoding a picture happen on threads of
//! their own, a picture that is not on screen is dropped when the pictures held pass [`BUDGET`], and a missing or damaged
//! file shows what is wrong with it in place of the picture.

use super::{
    ALL_PLACES, CANCEL_RUN, COULD_NOT_PICS, FEWER_PLACES, NO_DATA_FOLDER, NO_PICTURES,
    NO_PLACE_MATCH, PIC_BROKEN, PIC_LOADING, PIC_MISSING, PIC_NEW, PIC_PICK_A, PIC_PICK_B,
    PIC_SETS, PIC_SINGLE_NAME, PIC_ZOOM_HINT, PICS_RUNNING, PICS_RUNNING_NOTE, PICS_STARTED,
    PICTURES, PICTURES_NOTE, SEARCH_PLACES, STOPPING_PICS, TAKE_PICTURES, TAKE_PICTURES_HOVER,
    TAKE_PICTURES_NO_INSTANCE, card_header, run_panel,
};
use crate::icons::Icon;
use crate::pages::PageCx;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, segmented};
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::pictures::{Compare, State, ZOOMS};
use raul_ui_model::pages::mods_test::{Level, LogLine, State as TestState, short_date};
use raul_ui_service::pictures::{
    PictureSet, PicturesRequest, list_sets, new_run_folder, parse_result, scene_folder,
};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// How many bytes of pictures are held as textures at most (four bytes a pixel); the ones off screen go first.
pub const BUDGET: u64 = 96 * 1024 * 1024;

/// How many pictures are decoded at once.
const DECODING: usize = 2;

/// How often the folder of the sets is looked at again while the card is open.
const RESCAN: Duration = Duration::from_secs(5);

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
        std::thread::spawn(move || {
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

    /// Takes what the threads sent, starts the next decodes and drops pictures over the budget. Returns the sets found.
    fn pump(&mut self, ctx: &egui::Context) -> Option<(PathBuf, Vec<PictureSet>)> {
        self.tick += 1;
        let mut sets = None;
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Sets(scene, found) => sets = Some((scene, found)),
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

/// The card's state: what it shows, the sets it knows and the run that takes new ones.
#[derive(Debug, Default)]
pub struct PicturesTab {
    /// What is chosen: the place, the sets, the zoom.
    pub state: State,
    /// The sets found under the scene folder of the profile, oldest first.
    sets: Vec<PictureSet>,
    /// The scene folder the sets are those of.
    scene: Option<PathBuf>,
    /// A listing is on its way.
    scanning: bool,
    /// The sets must be listed again.
    stale: bool,
    last_scan: Option<Instant>,
    loader: Loader,
    job: Option<JobId>,
    started: Option<Instant>,
    stopping: bool,
}

/// What the card was asked this frame.
enum Ask {
    None,
    Take,
    Cancel,
}

/// "goodsprings" as "Goodsprings", "strip-skyline-from-south" as "Strip skyline from south".
pub fn place_name(id: &str) -> String {
    let spaced = id.replace(['-', '_'], " ");
    let mut chars = spaced.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

/// "28 Nov · profile": how a set is named in the pickers.
fn set_name(set: &PictureSet) -> String {
    format!("{} · {}", short_date(set.taken_at), set.variant)
}

impl PicturesTab {
    /// Whether a run that takes pictures is going.
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// The sets known now, oldest first.
    pub fn sets(&self) -> &[PictureSet] {
        &self.sets
    }

    /// The places any set has a picture of, sorted.
    fn places(&self) -> Vec<String> {
        let mut all: Vec<String> = self
            .sets
            .iter()
            .flat_map(|s| s.places.iter().cloned())
            .collect();
        all.sort();
        all.dedup();
        all
    }

    /// Follows the run that takes pictures: the card knows when it ends, whichever page is open.
    pub fn follow(
        &mut self,
        ctx: Option<&egui::Context>,
        cx: &mut PageCx<'_>,
        log: &mut TestState,
    ) {
        let Some(id) = self.job else {
            return;
        };
        if !cx.jobs.is_over(id) {
            if let Some(ctx) = ctx {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            return;
        }
        self.job = None;
        let elapsed = self.started.take().map_or(0, |at| at.elapsed().as_secs());
        if std::mem::take(&mut self.stopping) {
            self.stale = true;
            return;
        }
        let done = cx
            .jobs
            .output(id)
            .filter(|o| o.code == Some(0))
            .and_then(|o| parse_result(&o.stdout));
        if done.is_some() {
            cx.shell.toast(PIC_NEW);
            self.stale = true;
            // The new set is the one to look at, against the one that was newest.
            self.state.a = self.state.b.take();
            self.state.b = None;
            return;
        }
        let why = cx.jobs.output(id).map_or_else(
            || {
                cx.jobs
                    .failure(id)
                    .map_or_else(String::new, |f| f.what.clone())
            },
            super::super::settings::failure_of,
        );
        log.push_log(LogLine::new(
            Level::Error,
            &raul_ui_model::pages::mods_test::clock(elapsed),
            COULD_NOT_PICS,
            &why,
        ));
    }

    fn take(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        profile: &str,
        instance: &str,
        log: &mut TestState,
    ) {
        if self.job.is_some() {
            return;
        }
        let Some(data) = cx.jobs.data_folder() else {
            return;
        };
        let out = new_run_folder(&scene_folder(&data, profile), now_secs());
        let request = PicturesRequest {
            instance: Some(instance.into()),
            profile: Some(profile.to_owned()),
            out,
        };
        match cx.jobs.start_pictures(&request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(Instant::now());
                self.stopping = false;
                log.push_log(LogLine::new(Level::Info, "00:00", PICS_STARTED, ""));
                ui.ctx().request_repaint();
            }
            Err(e) => log.push_log(LogLine::new(
                Level::Error,
                "00:00",
                COULD_NOT_PICS,
                &format!("{e:?}"),
            )),
        }
    }

    fn cancel(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            cx.shell.status = Some(STOPPING_PICS.to_owned());
        }
    }

    /// Draws the card. `others_busy` is true while another run that needs the game goes.
    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        profile: Option<&str>,
        instance: Option<&str>,
        others_busy: bool,
        log: &mut TestState,
    ) {
        let profile_name = profile.unwrap_or("Default").to_owned();
        let data = cx.jobs.data_folder();
        let scene = data.as_ref().map(|d| scene_folder(d, &profile_name));
        if self.scene != scene {
            self.scene.clone_from(&scene);
            self.sets.clear();
            self.stale = true;
        }
        if let Some((from, found)) = self.loader.pump(ui.ctx()) {
            self.scanning = false;
            if self.scene.as_deref() == Some(from.as_path()) {
                self.sets = found;
            }
        }
        if let Some(scene) = &self.scene {
            let due = self.last_scan.is_none_or(|at| at.elapsed() >= RESCAN);
            if !self.scanning && (self.stale || due) {
                self.scanning = true;
                self.stale = false;
                self.last_scan = Some(Instant::now());
                self.loader.scan(ui.ctx(), scene);
            }
            ui.ctx().request_repaint_after(RESCAN);
        }
        let ids: Vec<String> = self.sets.iter().map(|s| s.id.clone()).collect();
        let places = self.places();
        self.state.settle(&places, &ids);
        let mut ask = Ask::None;
        widgets::card(ui, |ui| {
            let count = (!self.sets.is_empty())
                .then(|| PIC_SETS.replace("{n}", &self.sets.len().to_string()));
            card_header(ui, PICTURES, Some(Icon::Camera), |ui| {
                if let Some(count) = &count {
                    ui.label(RichText::new(count).color(t.muted.color()));
                }
            });
            ui.add_space(8.0);
            if self.job.is_some() {
                let secs = self.started.map_or(0, |at| at.elapsed().as_secs());
                run_panel(
                    ui,
                    t,
                    PICS_RUNNING,
                    &PICS_RUNNING_NOTE.replace("{s}", &secs.to_string()),
                    None,
                );
                ui.add_space(8.0);
            } else if self.sets.is_empty() {
                ui.label(RichText::new(NO_PICTURES).color(t.muted.color()));
                ui.add_space(8.0);
            } else {
                self.browser(ui, t, &places);
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(PICTURES_NOTE).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.job.is_some() {
                        if widgets::button(ui, ButtonKind::Ghost, CANCEL_RUN).clicked() {
                            ask = Ask::Cancel;
                        }
                        return;
                    }
                    let can = data.is_some() && instance.is_some() && !others_busy;
                    let hover = if data.is_none() {
                        NO_DATA_FOLDER
                    } else if instance.is_none() {
                        TAKE_PICTURES_NO_INSTANCE
                    } else {
                        TAKE_PICTURES_HOVER
                    };
                    let button = ui.add_enabled_ui(can, |ui| {
                        widgets::button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Camera),
                            TAKE_PICTURES,
                        )
                    });
                    let clicked = button.inner.clicked();
                    button.response.on_disabled_hover_text(hover);
                    if can && clicked {
                        ask = Ask::Take;
                    }
                });
            });
        });
        match (ask, instance) {
            (Ask::Take, Some(instance)) => self.take(ui, cx, &profile_name, instance, log),
            (Ask::Cancel, _) => self.cancel(cx),
            _ => {}
        }
    }

    /// The places, the controls and the pictures.
    #[allow(clippy::too_many_lines)]
    fn browser(&mut self, ui: &mut egui::Ui, t: &Tokens, places: &[String]) {
        ui.horizontal(|ui| {
            egui::Frame::new()
                .fill(t.raise2.color())
                .corner_radius(widgets::sizes::BUTTON_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(16, 0))
                .show(ui, |ui| {
                    ui.set_height(widgets::sizes::BUTTON_HEIGHT);
                    ui.set_width(220.0);
                    ui.horizontal_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        crate::icons::paint(ui.painter(), rect, Icon::Search, t.muted.color());
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 24.0],
                            egui::TextEdit::singleline(&mut self.state.query)
                                .hint_text(SEARCH_PLACES)
                                .frame(egui::Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER),
                        )
                        .accessible_name(SEARCH_PLACES);
                    });
                });
        });
        ui.add_space(8.0);
        let shown: Vec<String> = self
            .state
            .places_shown(places)
            .into_iter()
            .cloned()
            .collect();
        let offers_all = self.state.offers_all(places);
        let wrap = self.state.show_all || !offers_all || !self.state.query.trim().is_empty();
        let mut chosen: Option<String> = None;
        let mut chips = |ui: &mut egui::Ui| {
            for place in &shown {
                let on = self.state.place.as_ref() == Some(place);
                let kind = if on {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Ghost
                };
                let response = widgets::small_button(ui, kind, &place_name(place));
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::Button, true, on, place_name(place))
                });
                if response.clicked() {
                    chosen = Some(place.clone());
                }
            }
            if shown.is_empty() {
                ui.label(RichText::new(NO_PLACE_MATCH).color(t.muted.color()));
            }
        };
        ui.horizontal_top(|ui| {
            ui.scope(|ui| {
                ui.set_width(
                    (ui.available_width() - if offers_all { 90.0 } else { 0.0 }).max(80.0),
                );
                if wrap {
                    ui.horizontal_wrapped(&mut chips);
                } else {
                    egui::ScrollArea::horizontal()
                        .id_salt("test-places-strip")
                        .show(ui, |ui| {
                            ui.horizontal(&mut chips);
                        });
                }
            });
            if offers_all {
                let label = if self.state.show_all {
                    FEWER_PLACES.to_owned()
                } else {
                    ALL_PLACES.replace("{n}", &places.len().to_string())
                };
                if widgets::small_button(ui, ButtonKind::Ghost, &label).clicked() {
                    self.state.show_all = !self.state.show_all;
                }
            }
        });
        if let Some(place) = chosen {
            self.state.choose_place(&place);
        }
        ui.add_space(8.0);
        let Some(place) = self.state.place.clone() else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(place_name(&place)).strong());
            ui.label(RichText::new(PIC_ZOOM_HINT).color(t.muted.color()));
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
        ui.add_space(8.0);
        self.pictures(ui, t, &place);
    }

    /// The picture of the place from set A and from set B (or from B alone).
    fn pictures(&mut self, ui: &mut egui::Ui, t: &Tokens, place: &str) {
        let both = self.state.compare == Compare::SideBySide && self.state.a.is_some();
        let gap = 12.0;
        let width = if both {
            (ui.available_width() - gap) / 2.0
        } else {
            ui.available_width()
        };
        let mut picks: Vec<(char, Option<String>)> = Vec::new();
        if both {
            picks.push(('A', self.state.a.clone()));
        }
        picks.push(('B', self.state.b.clone()));
        let names: Vec<(String, String)> = self
            .sets
            .iter()
            .map(|s| (s.id.clone(), set_name(s)))
            .collect();
        let mut changed: Vec<(char, String)> = Vec::new();
        let pan = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let mut pan = (0.0_f32, 0.0_f32);
            for (which, id) in &picks {
                let Some(set) = id
                    .as_ref()
                    .and_then(|id| self.sets.iter().find(|s| &s.id == id))
                    .cloned()
                else {
                    continue;
                };
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width(width);
                        let moved =
                            self.one(ui, t, *which, &set, place, width, &names, &mut changed);
                        pan.0 += moved.0;
                        pan.1 += moved.1;
                    },
                );
            }
            pan
        });
        let _ = pan;
        for (which, id) in changed {
            if which == 'A' {
                self.state.a = Some(id);
            } else {
                self.state.b = Some(id);
            }
        }
    }

    /// One picture with its caption and its set picker; returns how far the person moved it.
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        clippy::format_push_string,
        clippy::if_not_else
    )]
    fn one(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        which: char,
        set: &PictureSet,
        place: &str,
        width: f32,
        names: &[(String, String)],
        changed: &mut Vec<(char, String)>,
    ) -> (f32, f32) {
        let file = set.file_of(place);
        let has = set.places.iter().any(|p| p == place);
        let aspect = match self.loader.get(&file) {
            Slot::Ready(texture, _) if has => {
                let s = texture.size_vec2();
                (s.y / s.x.max(1.0)).clamp(0.2, 2.0)
            }
            _ => 9.0 / 16.0,
        };
        let size = egui::vec2(width, (width * aspect).min(420.0));
        let name = if self.state.compare == Compare::Single {
            PIC_SINGLE_NAME.to_owned()
        } else {
            format!("Picture {which}")
        };
        // What the picture is, for assistive technology: where it is from, how it is zoomed, and what is wrong with it.
        let mut label = format!("{name}, {}, {}", place_name(place), set_name(set));
        if self.state.view.zoom > 1.0 {
            label.push_str(&format!(", zoom {:.0}x", self.state.view.zoom));
        }
        if self.state.view.pan != (0.0, 0.0) {
            label.push_str(", moved");
        }
        if !has {
            label.push_str(", no picture of this place in this set");
        } else {
            match self.loader.get(&file) {
                Slot::Loading => label.push_str(", loading"),
                Slot::Broken(why) => {
                    label.push_str(&format!(", cannot be shown: {}", short_why(why)));
                }
                Slot::Ready(..) => {}
            }
        }
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));
        ui.painter()
            .rect_filled(rect, widgets::sizes::ROW_RADIUS, t.sunk.color());
        let painter = ui.painter_at(rect);
        let view = self.state.view;
        if !has {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                PIC_MISSING.replace("{place}", &place_name(place)),
                egui::FontId::proportional(14.0),
                t.muted.color(),
            );
        } else {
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
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        PIC_BROKEN.replace("{why}", &short_why(why)),
                        egui::FontId::proportional(14.0),
                        t.err.color(),
                    );
                }
                Slot::Ready(texture, _) => {
                    let u0 = 0.5 - 0.5 / view.zoom - view.pan.0 / view.zoom;
                    let v0 = 0.5 - 0.5 / view.zoom - view.pan.1 / view.zoom;
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(u0, v0),
                        egui::pos2(u0 + 1.0 / view.zoom, v0 + 1.0 / view.zoom),
                    );
                    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
                }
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
        let mut moved = (0.0, 0.0);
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
            moved = (d.x / rect.width().max(1.0), d.y / rect.height().max(1.0));
            self.state.view.pan_by(moved.0, moved.1);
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
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if self.state.compare == Compare::Single {
                    "B".to_owned()
                } else {
                    which.to_string()
                })
                .strong(),
            );
            let selected = names
                .iter()
                .find(|(id, _)| *id == set.id)
                .map_or(String::new(), |(_, n)| n.clone());
            let pick = if which == 'A' { PIC_PICK_A } else { PIC_PICK_B };
            let combo = egui::ComboBox::from_id_salt(("test-pictures-set", which))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for (id, name) in names {
                        if ui.selectable_label(*id == set.id, name).clicked() && *id != set.id {
                            changed.push((which, id.clone()));
                        }
                    }
                });
            combo.response.accessible_name(pick);
        });
        moved
    }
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
        })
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
        let mut found = None;
        for _ in 0..400 {
            found = loader.pump(&ctx);
            if found.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let (from, sets) = found.expect("the listing came back");
        assert_eq!(from, scene);
        assert_eq!(sets.len(), 1);
    }
}
