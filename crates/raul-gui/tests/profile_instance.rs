// SPDX-License-Identifier: GPL-3.0-only
//! The profiles the window shows are profiles of the Instance: a profile made in the window exists in the Instance,
//! the profiles of an Instance without any are made when it is seen, and a job of a profile page names the profile
//! the window shows, so no command falls back to a profile the Instance does not have.
#![cfg(unix)]

use raul_testkit as _;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nvmod_instance::NvmodInstance;
use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, write_file};
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_gui::store::Store;
use raul_ui_service::registry;
use raul_ui_service::{Exec, Output};

const WAIT: Duration = Duration::from_secs(120);

/// A synthetic base game and an Instance on it with no profile at all, the state a fresh setup leaves before its
/// first profile.
fn instance_without_profiles(dir: &TempDir) -> PathBuf {
    let base = dir.path().join("base");
    BaseBuilder::steam().write(&base);
    write_file(
        &base,
        "Data/FalloutNV.esm",
        &PluginBuilder::master().build(),
    );
    let root = dir.path().join("instance");
    NvmodInstance::create(&root, &base).expect("the synthetic Instance");
    root
}

fn profiles_of(root: &Path) -> Vec<String> {
    NvmodInstance::open_read_only(root)
        .expect("the Instance opens")
        .profiles()
}

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _args: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

/// The window over a state file, with the Instance at `root` shown, as the window shows one it was given.
fn window(file: &Path, root: &Path) -> Harness<'static, App> {
    let file = file.to_path_buf();
    let jobs = Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "update-check",
        "update-status",
    ]);
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| App::new(jobs).with_store(Store::at(file), &cc.egui_ctx));
    h.state_mut().shell_mut().instance = Some(root.display().to_string());
    h.run_steps(4);
    h
}

#[test]
fn the_default_profile_of_a_window_is_made_in_an_instance_without_one() {
    let dir = TempDir::new("profile-instance-default");
    let root = instance_without_profiles(&dir);
    assert_eq!(profiles_of(&root), Vec::<String>::new());
    let file = dir.path().join("state.json");
    let _h = window(&file, &root);
    assert_eq!(profiles_of(&root), ["Default"]);
}

/// Opens the menu of the profile chip and picks the entry that starts with `entry`, as a person does.
fn menu(h: &mut Harness<'static, App>, entry: &str) {
    h.get_all_by_label_contains("Profile ")
        .next()
        .expect("the profile chip")
        .click();
    h.run_steps(4);
    h.get_by_label_contains(entry).click();
    h.run_steps(4);
}

#[test]
fn a_profile_made_from_the_menu_is_made_in_the_instance() {
    let dir = TempDir::new("profile-instance-menu");
    let root = instance_without_profiles(&dir);
    let file = dir.path().join("state.json");
    let mut h = window(&file, &root);
    menu(&mut h, "New profile");
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    let made = h.state().profiles().active().name.clone();
    drop(h);
    assert!(
        profiles_of(&root).contains(&made),
        "{made}: {:?}",
        profiles_of(&root)
    );
}

#[test]
fn a_duplicate_from_the_menu_copies_its_profile_in_the_instance() {
    let dir = TempDir::new("profile-instance-copy");
    let root = instance_without_profiles(&dir);
    let file = dir.path().join("state.json");
    let mut h = window(&file, &root);
    std::fs::write(root.join("profiles/Default/modlist.txt"), "+Mine\n").unwrap();
    menu(&mut h, "Duplicate");
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    let copy = h.state().profiles().active().name.clone();
    drop(h);
    let list = std::fs::read_to_string(root.join("profiles").join(&copy).join("modlist.txt"))
        .expect("the copy is a profile of the Instance");
    assert_eq!(list, "+Mine\n");
}

/// A job of a profile page names the profile the window shows, and the Instance finds it: no refusal for want of a
/// profile.
#[test]
fn a_profile_page_job_names_the_active_profile_and_the_instance_finds_it() {
    let dir = TempDir::new("profile-instance-job");
    let root = instance_without_profiles(&dir);
    NvmodInstance::open(&root)
        .unwrap()
        .create_profile("My profile")
        .unwrap();
    let entry = registry::command("mods-list").expect("the Installed page's command");
    let rest = registry::with_active_profile(
        entry,
        vec!["--instance".to_owned(), root.display().to_string()],
        "My profile",
    );
    let mut jobs = Jobs::real();
    let id = jobs
        .start(entry.action, entry.args(rest), entry.writes)
        .expect("started");
    assert!(jobs.wait_all(WAIT), "the job ends");
    let out = jobs.output(id).expect("its output");
    assert_eq!(out.code, Some(0), "{}{}", out.stdout, out.stderr);
    assert!(out.stdout.contains("\"My profile\""), "{}", out.stdout);
}
