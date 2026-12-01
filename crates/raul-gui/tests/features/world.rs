// SPDX-License-Identifier: GPL-3.0-only
//! The state one scenario carries: a synthetic world in its own temporary folder, and the app window on it.
//!
//! Every scenario gets its own folder: a Steam copy of Fallout: New Vegas (`nvmod-testkit`), a storage folder, a
//! configuration folder for the real `raul` command line (run in process through `InProcessExec`), and a state file
//! for the window (`Store::at`). Nothing reaches the owner's home, data folders or keychain: the Nexus key store is the
//! stub of `common`, and the run log is switched off.

use super::steps::start_jobs;
use crate::common::no_nexus;
use egui_kittest::Harness;
use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, write_file};
use raul_core::context::{Context, SpaceSeam};
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_gui::store::{AppState, Store};
use raul_ui_model::pages::setup::Step;
use raul_ui_service::{Exec, Hold, InProcessExec};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The synthetic world of one scenario. Dropping it removes its folder.
pub struct Fixture {
    root: TempDir,
    /// The free space the storage folders of this world report (the disk's is not read).
    pub space: SpaceSeam,
}

/// Where this platform's Steam keeps its root, relative to the person's home (the lookup in `raul-core`'s detection).
fn steam_root_in_home() -> &'static str {
    if cfg!(target_os = "macos") {
        "Library/Application Support/Steam"
    } else {
        ".local/share/Steam"
    }
}

/// The DLC of a New Vegas copy that reads as all found (the Game step's "all DLC found").
const NV_DLC: [&str; 9] = [
    "DeadMoney.esm",
    "HonestHearts.esm",
    "OldWorldBlues.esm",
    "LonesomeRoad.esm",
    "GunRunnersArsenal.esm",
    "CaravanPack.esm",
    "ClassicPack.esm",
    "MercenaryPack.esm",
    "TribalPack.esm",
];

impl Fixture {
    /// A world with a Steam library holding a New Vegas copy, which the game lookup finds, unless `game_found` is false
    /// (the "Game folder missing" situation: no copy on this machine). Nothing is configured: a first launch.
    pub fn new(game_found: bool) -> Fixture {
        let f = Fixture {
            root: TempDir::new("gui-features"),
            space: SpaceSeam::new(),
        };
        // The storage folder has the demo's 142 GB free until a step says otherwise.
        f.space.set(f.path("storage"), 142_000_000_000);
        if game_found {
            let library = f.steam_root();
            write_file(
                &f.path("home"),
                &format!("{}/steamapps/libraryfolders.vdf", steam_root_in_home()),
                format!(
                    "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
                    library.display()
                )
                .as_bytes(),
            );
            Fixture::write_new_vegas(&library.join("steamapps/common/Fallout New Vegas"));
        }
        f.raul(&["config", "set", "storage.root", &f.s("storage")]);
        f
    }

    /// Writes a New Vegas copy (version 1.4.0.525, all DLC) into `dir`, the way a Steam install holds one.
    pub fn write_new_vegas(dir: &Path) {
        BaseBuilder::steam().exe_version([1, 4, 0, 525]).write(dir);
        write_file(dir, "Data/FalloutNV.esm", &PluginBuilder::master().build());
        for dlc in NV_DLC {
            write_file(dir, &format!("Data/{dlc}"), b"synthetic");
        }
    }

    /// The Steam root of this world's home, where the lookup looks for libraries.
    pub fn steam_root(&self) -> PathBuf {
        self.path("home").join(steam_root_in_home())
    }

    /// The folder of the Steam copy of New Vegas this world has (or would have).
    pub fn steam_game(&self) -> PathBuf {
        self.steam_root().join("steamapps/common/Fallout New Vegas")
    }

    /// A path inside this world.
    pub fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    /// A path inside this world, as text.
    pub fn s(&self, p: &str) -> String {
        self.path(p).to_string_lossy().into_owned()
    }

    /// Runs the real `raul` command line on this world's configuration, and checks it succeeded.
    pub fn raul(&self, args: &[&str]) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let out = self.exec().run(&args).expect("raul runs");
        assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
    }

    /// The folders of this world's `raul` runs: its own configuration, its own home for the game lookup, and no run
    /// log.
    pub fn context(&self) -> Context {
        Context::new()
            .with_config_folder(self.path("config"))
            .with_search_home(self.path("home"))
            .with_space(self.space.clone())
            .without_run_log()
    }

    /// The real command line in this process, on this world's configuration.
    pub fn exec(&self) -> InProcessExec {
        InProcessExec::with_context(self.context())
    }
}

/// The window of one scenario.
pub struct Window {
    pub harness: Harness<'static, App>,
}

#[derive(Default, cucumber::World)]
pub struct World {
    /// The synthetic world, once a step has made it.
    pub scene: Option<Fixture>,
    /// The window, once it is opened.
    pub window: Option<Window>,
    /// The test situations the feature turned on (by their name in the feature file).
    pub situations: BTreeSet<String>,
    /// The state the window opens with, when a step set one before the window opened (setup finished, a profile).
    pub preset: Option<AppState>,
    /// Whether the Instance of a finished setup has one Mod on (the profile then has a setup to test).
    pub mod_on: bool,
    /// The wizard step the window opens on, once a Given step put the window there (the setup is then started).
    pub at_step: Option<Step>,
    /// Holds the TTW install where its first progress line is written, so a step acts while it stands still.
    pub ttw_hold: Option<Arc<Hold>>,
}

impl std::fmt::Debug for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("open", &self.window.is_some())
            .finish_non_exhaustive()
    }
}

impl World {
    /// Opens the demo on a synthetic world, once: the Background only says the state is cleared, so the first step
    /// that needs the window opens it, after the test situations are set.
    fn open(&mut self) {
        if self.window.is_some() {
            return;
        }
        self.build_window();
    }

    /// Opens the window on this scenario's world. A preset state (a finished setup) is written first, and the game
    /// folder is configured as the wizard leaves it when the game was found. A reload builds the window again on the
    /// same world, whose state file carries over.
    fn build_window(&mut self) {
        let game_found = !self.situations.contains("Game folder missing");
        let preset = self.preset.take();
        let mod_on = self.mod_on;
        let fixture = self.fixture();
        let path = fixture.path("state").join("state.json");
        if let Some(preset) = preset {
            let mut store = Store::at(path.clone());
            store.save(&preset);
            if game_found {
                let game = fixture
                    .steam_root()
                    .join("steamapps/common/Fallout New Vegas");
                fixture.raul(&["config", "set", "game.newvegas", &game.to_string_lossy()]);
                // A finished setup has its Instance, built from the game, in the storage folder.
                let instance = fixture.path("storage/instance");
                nvmod_instance::NvmodInstance::create(&instance, &game)
                    .expect("the synthetic Instance");
                fixture.raul(&["config", "set", "instance", &instance.to_string_lossy()]);
                if mod_on {
                    write_file(&instance, "profiles/Default/modlist.txt", b"+Mine\n");
                    write_file(&instance, "mods/Mine/Mine.esp", b"synthetic");
                }
            }
        }
        let state = Store::at(path);
        let hold = Hold::at(start_jobs::TTW_HOLD);
        let home = fixture.path("home");
        let jobs = Jobs::new(Arc::new(fixture.exec()))
            .with_context(fixture.context())
            .with_nexus(no_nexus())
            .holding_ttw(Arc::clone(&hold));
        let mut harness = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(move |cc| {
                raul_gui::set_up(&cc.egui_ctx);
                let mut app = App::new(jobs).with_store(state, &cc.egui_ctx);
                // The Downloads folder of the synthetic home, never the owner's.
                app.shell_mut().home = Some(home);
                app
            });
        harness.run_steps(8);
        self.ttw_hold = Some(hold);
        self.window = Some(Window { harness });
    }

    /// Drops the window and its world, so the next step that needs the window opens it again on the situations and
    /// the wizard step set now. A Given step that changes the world after the window opened uses this.
    pub fn reopen(&mut self) {
        self.window = None;
        self.scene = None;
        self.ttw_hold = None;
    }

    /// This scenario's synthetic world, made on first use. The test situations decide it, so the first use comes after
    /// the feature's Background and its situations.
    pub fn fixture(&mut self) -> &Fixture {
        if self.scene.is_none() {
            let game_found = !self.situations.contains("Game folder missing");
            let fixture = Fixture::new(game_found);
            start_jobs::prepare(&fixture, &self.situations, self.at_step);
            self.scene = Some(fixture);
        }
        self.scene.as_ref().expect("the world is made")
    }

    /// Closes the window and opens it again on the same world, as a reload of the page does.
    pub fn reload(&mut self) {
        self.win();
        self.window = None;
        self.build_window();
    }

    /// The window, which a step needs open.
    ///
    /// # Panics
    /// When no Background step opened it.
    pub fn win(&mut self) -> &mut Window {
        self.open();
        self.window.as_mut().expect("the window is open")
    }
}
