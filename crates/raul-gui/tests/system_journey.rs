// SPDX-License-Identifier: GPL-3.0-only
//! System tests: the first run and the main page actions, run for real.
//!
//! Each test runs in its own sandbox (`raul_systest::isolate`): a child process whose `HOME`, configuration and data
//! folders are its own, so nothing reaches the person's Toolbox folders (checked after every run). The world is
//! generated at test time (`raul_systest::world`). The commands are the ones the window starts: `CliService` over the
//! in-process command line, and the setup job of `raul-core` that the Setup wizard runs. No fake executor is used.

use raul_testkit as _;

use raul_systest::isolate;
use raul_systest::world::World;
use raul_ui_model::mods::ModStep;
use raul_ui_service::Exec;
use raul_ui_service::{
    CliService, DoctorRequest, InProcessExec, ModsRequest, Service, SetupRequest, SortRequest,
    TtwRequest,
};
use std::path::{Path, PathBuf};

fn s(p: &Path) -> String {
    p.to_str().expect("utf-8 path").to_owned()
}

/// The Instance folder the first run makes in the storage folder.
fn instance_of(world: &World) -> PathBuf {
    world.storage().join("Raul Instance")
}

/// A plugin that needs the master, as a mod archive's content.
fn mod_plugin() -> Vec<u8> {
    nvmod_testkit::PluginBuilder::new()
        .requires("FalloutNV.esm")
        .build()
}

/// Asserts the on-disk result of a first run: the base, the Default profile's plugin list and the Staging tree.
fn assert_first_run_on_disk(instance: &Path, game: &Path) {
    let instance_json = std::fs::read_to_string(instance.join("nvmod-instance.json"))
        .expect("the Instance file is written");
    // Compared as the same folder on disk: Windows may spell one path short (RUNNER~1) and the other long.
    let record: serde_json::Value =
        serde_json::from_str(&instance_json).expect("the Instance file is JSON");
    let base = record["base"].as_str().expect("the Instance names a base");
    assert_eq!(
        std::fs::canonicalize(base).ok(),
        std::fs::canonicalize(game).ok(),
        "the Instance must name the real game copy as its base, got: {instance_json}"
    );
    let plugins = std::fs::read_to_string(instance.join("profiles/Default/plugins.txt"))
        .expect("the first Profile is made");
    assert!(plugins.contains("FalloutNV.esm"), "{plugins}");
    assert!(
        instance.join("staging/Default").is_dir(),
        "the Staging tree is built for the profile"
    );
}

#[test]
fn guard_a_run_is_confined_to_its_sandbox() {
    isolate::run("guard_a_run_is_confined_to_its_sandbox", |sandbox| {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .expect("HOME is set");
        assert!(
            home.starts_with(sandbox.root()),
            "HOME is {}",
            home.display()
        );
        let config = std::env::var_os("RAUL_CONFIG_DIR")
            .map(PathBuf::from)
            .expect("config dir");
        assert!(config.starts_with(sandbox.root()));
        assert_eq!(std::env::var("RAUL_NO_KEYRING").as_deref(), Ok("1"));
    });
}

#[test]
fn setup_first_run_with_ttw_and_a_mod_builds_the_instance() {
    isolate::run(
        "setup_first_run_with_ttw_and_a_mod_builds_the_instance",
        |sandbox| {
            let world = World::new(&sandbox.work())
                .with_fallout3()
                .with_ttw_package();
            let archive =
                world.mod_archive("Example Mod.zip", &[("Example Mod.esp", &mod_plugin())]);
            let instance = instance_of(&world);
            let mut req =
                SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
            req.fallout3 = world.fallout3().map(s);
            req.package = world.package().map(s);
            req.mods = vec![s(&archive)];
            req.skip_nv_rs = false;
            let svc = CliService::new(InProcessExec::new());
            let report = svc
                .setup(&req)
                .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
            assert!(
                report.finish.failed_step.is_none(),
                "a step failed: {:?}",
                report.finish.failed_step
            );
            assert_first_run_on_disk(&instance, world.game());
            assert!(
                instance.join("mods/Example Mod").is_dir(),
                "the mod archive is installed into the Instance"
            );
        },
    );
}

#[test]
fn sort_apply_writes_the_load_order_of_a_built_instance() {
    isolate::run(
        "sort_apply_writes_the_load_order_of_a_built_instance",
        |sandbox| {
            let world = World::new(&sandbox.work());
            let instance = instance_of(&world);
            let svc = CliService::new(InProcessExec::new());
            let req = SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
            svc.setup(&req)
                .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
            let report = svc
                .sort(&SortRequest {
                    instance: s(&instance),
                    profile: None,
                    masterlist: s(world.masterlist()),
                    apply: true,
                })
                .unwrap_or_else(|e| panic!("the sort failed: {e:?}"));
            assert!(report.applied.is_some(), "an apply writes the order");
        },
    );
}

#[test]
fn mods_disable_then_enable_round_trips_through_the_profile() {
    isolate::run(
        "mods_disable_then_enable_round_trips_through_the_profile",
        |sandbox| {
            let world = World::new(&sandbox.work());
            let instance = instance_of(&world);
            let archive =
                world.mod_archive("Example Mod.zip", &[("Example Mod.esp", &mod_plugin())]);
            let svc = CliService::new(InProcessExec::new());
            let mut req =
                SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
            req.mods = vec![s(&archive)];
            svc.setup(&req)
                .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
            let modlist = |_: &str| {
                std::fs::read_to_string(instance.join("profiles/Default/modlist.txt")).unwrap()
            };
            assert!(modlist("before").contains("Example Mod"));
            svc.mods_change(&ModsRequest {
                instance: s(&instance),
                profile: None,
                step: ModStep::Disable(vec!["Example Mod".into()]),
                dry_run: false,
            })
            .unwrap_or_else(|e| panic!("disable failed: {e:?}"));
            assert!(modlist("after disable").contains("-Example Mod"));
            svc.mods_change(&ModsRequest {
                instance: s(&instance),
                profile: None,
                step: ModStep::Enable(vec!["Example Mod".into()]),
                dry_run: false,
            })
            .unwrap_or_else(|e| panic!("enable failed: {e:?}"));
            assert!(modlist("after enable").contains("+Example Mod"));
        },
    );
}

#[test]
fn doctor_passes_on_a_first_run_instance() {
    isolate::run("doctor_passes_on_a_first_run_instance", |sandbox| {
        let world = World::new(&sandbox.work());
        let instance = instance_of(&world);
        let svc = CliService::new(InProcessExec::new());
        let req = SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
        svc.setup(&req)
            .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
        svc.doctor(&DoctorRequest {
            instance: s(&instance),
            profile: None,
            masterlist: Some(s(world.masterlist())),
        })
        .unwrap_or_else(|e| panic!("the Doctor found a problem: {e:?}"));
    });
}

#[test]
fn ttw_installs_into_a_built_instance() {
    isolate::run("ttw_installs_into_a_built_instance", |sandbox| {
        let world = World::new(&sandbox.work())
            .with_fallout3()
            .with_ttw_package();
        let instance = instance_of(&world);
        let svc = CliService::new(InProcessExec::new());
        let req = SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
        svc.setup(&req)
            .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
        let report = svc
            .ttw(&TtwRequest {
                instance: Some(s(&instance)),
                profile: None,
                fallout3: world.fallout3().map(s),
                newvegas: None,
                package: world.package().map(s),
                dry_run: false,
                resume: false,
            })
            .unwrap_or_else(|e| panic!("the TTW install failed: {e:?}"));
        assert!(
            report.files.is_some_and(|n| n > 0),
            "the install writes files"
        );
    });
}

#[test]
fn lod_generate_writes_the_lod_output_of_a_built_instance() {
    isolate::run(
        "lod_generate_writes_the_lod_output_of_a_built_instance",
        |sandbox| {
            let world = World::new(&sandbox.work()).with_terrain_world();
            let instance = instance_of(&world);
            let svc = CliService::new(InProcessExec::new());
            let req = SetupRequest::fresh(&s(&instance), &s(world.game()), &s(world.masterlist()));
            svc.setup(&req)
                .unwrap_or_else(|e| panic!("the first run failed: {e:?}"));
            // The test sandbox is inside the repository, where LOD is refused unless the Profile allows it.
            std::fs::write(
                instance.join("profiles/Default/raul-lod.toml"),
                "allow_in_repo = true\n",
            )
            .unwrap();
            let args: Vec<String> = ["lod", "generate", "--instance", &s(&instance), "--json"]
                .iter()
                .map(|w| (*w).to_owned())
                .collect();
            let out = InProcessExec::new()
                .run(&args)
                .expect("the command line runs");
            assert_eq!(
                out.code,
                Some(0),
                "lod generate failed:\n{}\n{}",
                out.stdout,
                out.stderr
            );
            assert!(
                instance.join(".raul/lod/Default/out").is_dir(),
                "the LOD output folder is written"
            );
        },
    );
}
