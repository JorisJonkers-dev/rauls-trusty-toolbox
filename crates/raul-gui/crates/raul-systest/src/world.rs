// SPDX-License-Identifier: GPL-3.0-only
//! The synthetic world: game copies, plugins, archives and a masterlist, written in code at test time.
//!
//! Nothing here is game data. The executable is a synthetic PE stub, the plugins are header-only records with the master
//! flag and masters (the layout `loot-rs` and `nvmod-plugins` read), the archives are small BSA and zip files, and the
//! TTW package is a synthetic manifest with the operations ttwright supports. The layout matches what the Toolbox
//! expects from a real install, so a step that needs a `Data` folder, a plugin with masters or a Staging tree is
//! exercised for real.

use lodwright_testkit::land::Heights;
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use nvmod_testkit::{BaseBuilder, BsaBuilder, PluginBuilder, ZipBuilder};
use std::path::{Path, PathBuf};
use ttwright_testkit::{
    Fixture, LOOSE, PATCH_SOURCE, PATCH_TARGET, archive, game_copy, mpi_package, vcdiff, wav, write,
};

/// A LOOT masterlist with no entries: the Load order sort runs on it with nothing to say.
pub const MASTERLIST: &str =
    "globals:\n  - {type: say, content: 'Masterlist for system tests'}\nplugins: []\n";

/// The synthetic New Vegas copy's plugins, as `(file name, bytes)`: the master and a plugin that needs it.
#[must_use]
pub fn new_vegas_plugins() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("FalloutNV.esm", PluginBuilder::master().build()),
        (
            "DeadMoney.esm",
            PluginBuilder::master().requires("FalloutNV.esm").build(),
        ),
        (
            "Example Mod.esp",
            PluginBuilder::new().requires("FalloutNV.esm").build(),
        ),
    ]
}

/// Where this platform's Steam keeps its root, relative to the person's home (the lookup of `raul-core`'s detection).
fn steam_root_in_home() -> &'static str {
    if cfg!(target_os = "macos") {
        "Library/Application Support/Steam"
    } else {
        ".local/share/Steam"
    }
}

/// A synthetic game folder with a Fallout 3 copy and the TTW package, when asked for.
#[derive(Debug, Clone)]
pub struct World {
    work: PathBuf,
    game: PathBuf,
    storage: PathBuf,
    downloads: PathBuf,
    masterlist: PathBuf,
    fallout3: Option<PathBuf>,
    package: Option<PathBuf>,
}

impl World {
    /// A New Vegas copy under `work/game`: `FalloutNV.exe`, `steam_api.dll`, `Data` with the plugins of
    /// [`new_vegas_plugins`] and a BSA, and the masterlist at `work/masterlist.yaml`. The storage and downloads folders
    /// exist and are empty.
    ///
    /// # Panics
    /// When a file cannot be written.
    #[must_use]
    pub fn new(work: &Path) -> World {
        World::new_at(work, work.join("game"))
    }

    /// The same world, with the New Vegas copy in the Steam library of `home` (`steamapps/common/Fallout New Vegas`,
    /// listed in `steamapps/libraryfolders.vdf`), where the game lookup of a person's machine finds it. Everything else
    /// is under `work`, as with [`World::new`].
    ///
    /// # Panics
    /// When a file cannot be written.
    #[must_use]
    pub fn in_steam_library(work: &Path, home: &Path) -> World {
        let root = home.join(steam_root_in_home());
        let library = format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            root.display()
        );
        write(
            &root.join("steamapps/libraryfolders.vdf"),
            library.as_bytes(),
        );
        World::new_at(work, root.join("steamapps/common/Fallout New Vegas"))
    }

    fn new_at(work: &Path, game: PathBuf) -> World {
        BaseBuilder::steam().write(&game);
        for (name, bytes) in new_vegas_plugins() {
            write(&game.join("Data").join(name), &bytes);
        }
        let bsa = BsaBuilder::new().file("meshes\\base.nif", 16).bytes();
        write(&game.join("Data/Fallout - Meshes.bsa"), &bsa);
        let downloads = work.join("downloads");
        let storage = work.join("storage");
        std::fs::create_dir_all(&downloads).expect("create downloads");
        std::fs::create_dir_all(&storage).expect("create storage");
        let masterlist = work.join("masterlist.yaml");
        write(&masterlist, MASTERLIST.as_bytes());
        World {
            work: work.to_path_buf(),
            game,
            storage,
            downloads,
            masterlist,
            fallout3: None,
            package: None,
        }
    }

    /// Adds a Fallout 3 copy under `work/fallout3`, with the files the TTW manifest reads.
    ///
    /// # Panics
    /// When a file cannot be written.
    #[must_use]
    pub fn with_fallout3(mut self) -> World {
        let fo3 = game_copy(
            &self.work.join("fallout3"),
            "Fallout3.exe",
            &[
                ("loose.txt", LOOSE),
                ("patchme.bin", PATCH_SOURCE),
                ("sound/a.wav", &wav(44_100, 4_410)),
                (
                    "Synthetic.bsa",
                    &archive(&[("meshes\\a.nif", b"synthetic mesh")]),
                ),
                ("Fallout3.esm", &PluginBuilder::master().build()),
            ],
        );
        self.fallout3 = Some(fo3);
        self
    }

    /// Replaces the New Vegas master with a synthetic world of four terrain cells, so the LOD generation has land to
    /// read (the world is the one the lodwright tests use). Its masters are none: it is the game's master.
    ///
    /// # Panics
    /// When the file cannot be written.
    #[must_use]
    pub fn with_terrain_world(self) -> World {
        let world = SyntheticWorld::new(0xB00, "Island")
            .cell(2, 2, Heights::flat(16.0))
            .cell(3, 2, Heights::flat(24.0))
            .cell(2, 3, Heights::flat(32.0))
            .cell(3, 3, Heights::flat(8.0));
        // lodwright's world plugin carries no master flag; the game master must have one (LOOT checks it).
        let mut bytes = world_plugin(&[], &world, false);
        bytes[8] |= 1;
        write(&self.game.join("Data/FalloutNV.esm"), &bytes);
        self
    }

    /// Adds the TTW package `work/packages/Synthetic.mpi` (needs [`World::with_fallout3`]). Its manifest is the one
    /// `ttwright_testkit`'s fixture declares, with one asset of each supported operation.
    ///
    /// # Panics
    /// When there is no Fallout 3 copy yet, or a file cannot be written.
    #[must_use]
    pub fn with_ttw_package(mut self) -> World {
        assert!(
            self.fallout3.is_some(),
            "the TTW package needs a Fallout 3 copy"
        );
        let bytes = mpi_package(
            &Fixture::manifest().build(),
            &[
                ("new.txt", b"new synthetic file"),
                ("patched.bin.xd3", &vcdiff(PATCH_SOURCE, PATCH_TARGET)),
            ],
        );
        let package = self.work.join("packages/Synthetic.mpi");
        write(&package, &bytes);
        self.package = Some(package);
        self
    }

    /// Writes a zip archive `file_name` into the downloads folder, with `files` as `(path, bytes)`, and returns it.
    ///
    /// # Panics
    /// When the archive cannot be written.
    #[must_use]
    pub fn mod_archive(&self, file_name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let mut zip = ZipBuilder::new();
        for (name, bytes) in files {
            zip = zip.file(name, bytes);
        }
        let path = self.downloads.join(file_name);
        zip.write(&path);
        path
    }

    /// The New Vegas copy (the base the Instance is made from).
    #[must_use]
    pub fn game(&self) -> &Path {
        &self.game
    }

    /// The storage folder the Toolbox keeps its Instances in.
    #[must_use]
    pub fn storage(&self) -> &Path {
        &self.storage
    }

    /// The downloads folder the mod archives are written to.
    #[must_use]
    pub fn downloads(&self) -> &Path {
        &self.downloads
    }

    /// The masterlist file for the Load order sort and the check.
    #[must_use]
    pub fn masterlist(&self) -> &Path {
        &self.masterlist
    }

    /// The Fallout 3 copy, when [`World::with_fallout3`] was called.
    #[must_use]
    pub fn fallout3(&self) -> Option<&Path> {
        self.fallout3.as_deref()
    }

    /// The TTW package, when [`World::with_ttw_package`] was called.
    #[must_use]
    pub fn package(&self) -> Option<&Path> {
        self.package.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_vegas_copy_has_its_executable_and_plugins_with_masters() {
        let dir = std::env::temp_dir().join(format!("raul-world-{}", std::process::id()));
        let world = World::new(&dir);
        assert!(world.game().join("FalloutNV.exe").is_file());
        let esp = std::fs::read(world.game().join("Data/Example Mod.esp")).unwrap();
        assert!(esp.windows(11).any(|w| w == b"FalloutNV.e"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
