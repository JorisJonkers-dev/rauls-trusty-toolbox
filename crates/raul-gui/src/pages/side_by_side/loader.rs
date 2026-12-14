// SPDX-License-Identifier: GPL-3.0-only
//! The loader of the Side by side page: it lists the sets of pictures and decodes a picture on threads of its own, and
//! keeps the textures under [`BUDGET`]. A missing or damaged file is a [`Slot::Broken`] with its reason.

use eframe::egui;
use raul_ui_service::pictures::{PictureSet, list_sets};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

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
#[derive(Clone)]
pub enum Slot {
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
    pub(super) hold: std::sync::Arc<std::sync::atomic::AtomicBool>,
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
    pub(super) fn scan(&self, ctx: &egui::Context, scene: &Path) {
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
    pub(super) fn get(&mut self, file: &Path) -> &Slot {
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
    pub(super) fn pump(&mut self, ctx: &egui::Context) -> Vec<(PathBuf, Vec<PictureSet>)> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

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
}
