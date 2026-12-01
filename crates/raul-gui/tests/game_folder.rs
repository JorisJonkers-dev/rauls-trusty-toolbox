// SPDX-License-Identifier: GPL-3.0-only
//! An Instance records its base copy when it is made, so the base has to be the game folder the person chose, and an
//! Instance made for another folder is found out. The tools run in this process on synthetic folders in a temp dir.
#![cfg(unix)]
#![allow(clippy::disallowed_methods)]

use nvmod_testkit::{BaseBuilder, TempDir};
use raul_core::context::Context;
use raul_gui::jobs::Jobs;
use raul_ui_model::pages::setup::init_and_profile_commands;
use raul_ui_service::{Exec, InProcessExec};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        Fixture {
            root: TempDir::new(name),
        }
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn s(&self, p: &str) -> String {
        self.path(p).to_string_lossy().into_owned()
    }

    /// The folders this fixture's runs use: its own configuration, and no run log, so nothing reaches the real home.
    fn exec(&self) -> InProcessExec {
        InProcessExec::with_context(
            Context::new()
                .with_config_folder(self.path("config"))
                .without_run_log(),
        )
    }

    /// A synthetic New Vegas folder: FalloutNV.exe, a Steam marker and Data/FalloutNV.esm.
    fn game(&self, p: &str) -> PathBuf {
        let dir = self.path(p);
        BaseBuilder::steam().write(&dir);
        dir
    }

    fn run(&self, words: &[String]) -> Option<i64> {
        let out = self.exec().run(words).unwrap();
        if out.code != Some(0) {
            eprintln!("{words:?}: {}", out.stderr);
        }
        out.code
    }
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_owned()).collect()
}

/// The base copy an Instance records, as the file says it.
fn recorded_base(instance: &Path) -> PathBuf {
    raul_core::game_folder::recorded_base(instance).expect("the Instance records its base")
}

#[test]
fn the_wizards_init_records_the_game_folder_that_was_configured() {
    let f = Fixture::new("game-folder-init");
    let game = f.game("game");
    let instance = f.path("storage/instance");
    let set = |key: &str, value: &str| words(&["config", "set", key, value]);
    assert_eq!(f.run(&set("game.newvegas", &f.s("game"))), Some(0));
    // The Engine step runs these two commands for an Instance that is not there yet.
    let [init, profile] =
        init_and_profile_commands(&f.s("game"), &instance.to_string_lossy()).map(|c| c.words);
    assert_eq!(f.run(&init), Some(0));
    assert_eq!(f.run(&profile), Some(0));
    let base = recorded_base(&instance);
    assert_eq!(
        std::fs::canonicalize(&base).unwrap(),
        std::fs::canonicalize(&game).unwrap(),
        "the Instance's base is the configured game folder"
    );
}

#[test]
fn an_instance_is_not_made_from_a_folder_without_a_data_folder() {
    let f = Fixture::new("game-folder-no-data");
    let base = f.path("not-the-game");
    BaseBuilder::steam().without_data().write(&base);
    let instance = f.path("storage/instance");
    let [init, _] = init_and_profile_commands(&f.s("not-the-game"), &instance.to_string_lossy());
    assert_ne!(f.run(&init.words), Some(0), "the init is refused");
    assert!(
        !instance.join("nvmod-instance.json").exists(),
        "nothing was written for a folder with no Data folder"
    );
}

#[test]
fn an_instance_made_for_another_folder_is_found_out_and_the_person_is_told_how_to_repair_it() {
    let f = Fixture::new("game-folder-mismatch");
    let game = f.game("game");
    let other = f.game("other-game");
    let instance = f.path("storage/instance");
    let [init, _] = init_and_profile_commands(&f.s("game"), &instance.to_string_lossy());
    assert_eq!(f.run(&init.words), Some(0));
    assert_eq!(
        raul_core::game_folder::mismatch(&instance, &game),
        None,
        "an Instance made for the folder it is checked against is left alone"
    );
    let why = raul_core::game_folder::mismatch(&instance, &other)
        .expect("an Instance made for another folder is reported");
    assert!(why.contains("run setup again"), "{why}");
    assert!(why.contains(&instance.display().to_string()), "{why}");
}

#[test]
fn the_window_reaches_no_data_folder_unless_it_is_given_one() {
    let jobs = Jobs::new(Arc::new(InProcessExec::new()));
    assert!(jobs.data_folder().is_none());
}
