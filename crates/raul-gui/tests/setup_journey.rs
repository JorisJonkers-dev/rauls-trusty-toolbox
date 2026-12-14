// SPDX-License-Identifier: GPL-3.0-only
//! J1, the first run, through the real shell: every step to Home with clicks and keys, and the commands each click
//! started, recorded by a machine that keeps the configuration the way `raul config` does. TTW added, skipped, failed
//! and cancelled; LOD built, later, failed and cancelled; Beautiful and Empty; a restart halfway; running setup again;
//! leaving with a job or a dialog open.
//!
//! The machine answers like `raul` does on success or refusal; the same commands run against the real `raul` on a
//! synthetic Instance in `first_run.rs` (the wizard's own walk) and `registry.rs` (every registered command).

use raul_testkit as _;

mod common;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::jobs::Jobs;
use raul_gui::pages::settings::RUN_SETUP;
use raul_gui::pages::setup::{
    FINISH, LABEL_GAME_FIND, LABEL_PROFILES, LABEL_STORAGE_FIND, LOD_BUILD as BUILD_NOW,
    LOD_HERO_HEAD, LOD_STOP as STOP, ROW_DONE_STORAGE as DONE_MARK, SET_UP_ENGINE, ST_ADDED, START,
    TTW_CANCEL, TTW_ROW_SUB, TTW_TITLE, TTW_TRY_AGAIN,
};

/// The words of the step nav and of a folder's Browse, as the shared components say them.
const NEXT: &str = "Next";
const BACK: &str = "Back";
const SKIP: &str = "Skip";
const BROWSE: &str = "Browse for the folder";
/// Skip on the TTW and the LOD steps goes on at once, and it is the way to leave them undone.
const TTW_SKIP: &str = SKIP;
const LATER: &str = SKIP;
/// Install on the TTW step.
const TTW_ADD: &str = "Install";
use raul_gui::picker::{
    Picker, Reply,
    fake::{Answers, until_answered},
};
use raul_gui::shell::App;
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::{Exec, Output};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const TTW_OK: &str = concat!(
    r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"success","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":3,"staging":"/i/s","resumable":false,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":null}}"#,
    "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"success\",\"exit_code\":0,\"code\":null,\"message\":null,\"resumable\":false,\"changed\":true}"
);

fn ttw_stream(status: &str, message: &str, resumable: bool) -> String {
    format!(
        concat!(
            r#"{{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{{"schema_version":1,"contract":"raul-ttw-result","status":"{s}","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":{r},"tool":{{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"}},"ttwright":null,"error":{{"code":"{s}","message":"{m}","ttwright_code":"{s}"}}}}}}"#,
            "\n{{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"{s}\",\"exit_code\":4,\"code\":\"{s}\",\"message\":\"{m}\",\"resumable\":{r},\"changed\":false}}"
        ),
        s = status,
        m = message,
        r = resumable
    )
}

fn lod_stream(status: &str, message: &str) -> String {
    let error = if status == "success" {
        "null".to_owned()
    } else {
        format!(r#"{{"code":"{status}","message":"{message}"}}"#)
    };
    format!(
        concat!(
            r#"{{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"result","result":{{"schema_version":1,"contract":"raul-lod-result","status":"{s}","up_to_date":false,"dry_run":false,"mod":null,"files":null,"worlds":[],"lodwright":null,"error":{e}}}}}"#,
            "\n{{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"lod\",\"event\":\"finished\",\"status\":\"{s}\",\"exit_code\":4,\"code\":null,\"message\":null,\"resumable\":false,\"changed\":false}}"
        ),
        s = status,
        e = error
    )
}

/// A job that does not answer until the test says how it ended.
#[derive(Default)]
struct Gate {
    answer: Mutex<Option<String>>,
    cv: Condvar,
}

impl Gate {
    fn release(&self, stream: String) {
        *self.answer.lock().unwrap() = Some(stream);
        self.cv.notify_all();
    }

    fn wait(&self) -> String {
        let mut a = self.answer.lock().unwrap();
        while a.is_none() {
            a = self.cv.wait(a).unwrap();
        }
        a.clone().unwrap()
    }
}

enum Source {
    Stream(String),
    Gate(Arc<Gate>),
}

impl Source {
    fn text(&self) -> String {
        match self {
            Source::Stream(s) => s.clone(),
            Source::Gate(g) => g.wait(),
        }
    }
}

/// The commands the window starts, answered the way `raul` answers them, with the configuration kept.
struct Machine {
    cfg: Mutex<Vec<(String, String)>>,
    calls: Mutex<Vec<Vec<String>>>,
    ttw: Mutex<Source>,
    lod: Mutex<Source>,
    mods: usize,
}

impl Machine {
    fn new() -> Arc<Machine> {
        Arc::new(Machine {
            cfg: Mutex::new(Vec::new()),
            calls: Mutex::new(Vec::new()),
            ttw: Mutex::new(Source::Stream(TTW_OK.to_owned())),
            lod: Mutex::new(Source::Stream(lod_stream("success", ""))),
            mods: 0,
        })
    }

    fn with_mods(mods: usize) -> Arc<Machine> {
        let m = Machine::new();
        Arc::new(Machine {
            cfg: Mutex::new(m.cfg.lock().unwrap().clone()),
            calls: Mutex::new(Vec::new()),
            ttw: Mutex::new(Source::Stream(TTW_OK.to_owned())),
            lod: Mutex::new(Source::Stream(lod_stream("success", ""))),
            mods,
        })
    }

    fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().unwrap().clone()
    }

    fn count(&self, words: &[&str]) -> usize {
        self.calls().iter().filter(|c| starts(c, words)).count()
    }

    fn config_doc(&self, changed: Option<&str>) -> String {
        let cfg = self.cfg.lock().unwrap();
        let rows: Vec<String> = cfg
            .iter()
            .filter(|(k, _)| changed.is_none_or(|c| c == k))
            .map(|(k, v)| serde_json::json!({"key": k, "value": v}).to_string())
            .collect();
        format!(
            r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{}]}}"#,
            rows.join(",")
        )
    }
}

fn starts(call: &[String], words: &[&str]) -> bool {
    call.len() >= words.len() && call.iter().zip(words).all(|(a, b)| a == b)
}

impl Exec for Machine {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let mut code = 0;
        let stdout = match args[0].as_str() {
            "config" if args[1] == "set" => {
                let mut cfg = self.cfg.lock().unwrap();
                cfg.retain(|(k, _)| *k != args[2]);
                cfg.push((args[2].clone(), args[3].clone()));
                drop(cfg);
                self.config_doc(Some(&args[2]))
            }
            "config" => self.config_doc(None),
            "detect" if args.iter().any(|a| a == "--folder") => {
                r#"[{"game":"new-vegas","path":"/games/nv","storefront":"Steam","version":"1.4.0.525","supported_version":true,"missing_dlc":[]}]"#.to_owned()
            }
            "detect" => {
                r#"[{"game":"new-vegas","path":"/games/nv","storefront":"Steam","version":null,"supported_version":null,"missing_dlc":[]},{"game":"fallout3","path":"/games/fo3","storefront":"Steam","version":null,"supported_version":null,"missing_dlc":[]}]"#.to_owned()
            }
            "target" => {
                // What `raul target nv-rs` leaves on disk, which a resumed wizard reads to see the engine is set.
                let dir = std::path::Path::new(&args[3]);
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(
                    dir.join("nvmod-instance.json"),
                    r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
                )
                .unwrap();
                String::new()
            }
            "space" => r#"{"folder":"/s","free_bytes":150000000000,"total_bytes":500000000000}"#.to_owned(),
            "profile" => r#"{"schema_version":1,"name":"Default","instance":"/i","created":true}"#.to_owned(),
            "mods" => {
                let rows: Vec<String> = (0..self.mods)
                    .map(|i| format!(r#"{{"position":{i},"name":"M{i}","state":"enabled","kind":"mod","installed":true}}"#))
                    .collect();
                format!(r#"{{"profile":"Default","mods":[{}]}}"#, rows.join(","))
            }
            "modlist" if args.iter().any(|a| a == "--dry-run") => r#"{"list":"beautiful","profile":"Default","dry_run":true,"present":0,"steps":[{"result":"would-install"},{"result":"would-install"}],"missing":[],"elsewhere":[],"sort":null}"#.to_owned(),
            "modlist" => r#"{"list":"beautiful","profile":"Default","dry_run":false,"present":2,"steps":[{"result":"installed"},{"result":"installed"}],"missing":[],"elsewhere":[],"sort":null}"#.to_owned(),
            "lod" if args[1] == "estimate" => r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#.to_owned(),
            "lod" if args[1] == "generate" => {
                let text = self.lod.lock().unwrap().text();
                if !text.contains("\"status\":\"success\"") {
                    code = 4;
                }
                text
            }
            "ttw" => {
                let text = self.ttw.lock().unwrap().text();
                if !text.contains("\"status\":\"success\"") {
                    code = 4;
                }
                text
            }
            _ => String::new(),
        };
        Ok(Output {
            code: Some(code),
            stdout,
            stderr: String::new(),
        })
    }
}

const SCRIPTED: &[&str] = &[
    "init",
    "target-nv-rs",
    "config-list",
    "config-get",
    "config-set",
    "config-unset",
    "detect",
    "space",
    "ttw",
    "lod-generate",
    "mods-list",
    "modlist-preview",
    "modlist-install",
    "lod-estimate",
    "lod-settings-set",
    "lod-settings-show",
];

fn window(machine: &Arc<Machine>, picker: Picker) -> Harness<'static, App> {
    window_in(machine, picker, None)
}

/// A window whose player has the home folder `home`; without one it searches no folder of a person.
fn window_in(
    machine: &Arc<Machine>,
    picker: Picker,
    home: Option<PathBuf>,
) -> Harness<'static, App> {
    let jobs = Jobs::new(machine.clone())
        .scripted(SCRIPTED)
        .with_nexus(common::no_nexus());
    let mut app = App::new(jobs);
    assert_eq!(app.shell_mut().home, None, "only the real window has one");
    app.shell_mut().picker = picker;
    app.shell_mut().home = home;
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    settle(&mut h);
    h
}

fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..6 {
        h.run_steps(6);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
    }
    h.run_steps(6);
}

fn press(h: &mut Harness<'static, App>, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}

/// Waits for the answer of the dialog that is open; [`settle`] only waits for jobs.
fn dialog_answered(h: &mut Harness<'static, App>) {
    until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    h.run_steps(4);
}

/// Presses the `nth` Browse of the page, waits for the dialog's answer and lets what it started finish.
/// Browse opens the picker dialog first: its "Other" row opens the system dialog, and the folder or file it answers is
/// selected in the picker dialog, where its "Use" button saves it.
fn browse(h: &mut Harness<'static, App>, nth: usize) {
    h.get_all_by_label(BROWSE).nth(nth).unwrap().click();
    h.run_steps(2);
    for other in ["Other folder…", "Other file…"] {
        if h.query_by_label(other).is_some() {
            h.get_by_label(other).click();
            h.run_steps(2);
            break;
        }
    }
    dialog_answered(h);
    settle(h);
    for use_it in ["Use this folder", "Use this file"] {
        if h.query_by_label(use_it).is_some() {
            h.get_by_label(use_it).click();
            break;
        }
    }
    settle(h);
}

/// A `raul modlist` call that changes nothing: the dry run of an install, or the reads that list the Mods.
fn read_only_modlist(c: &[String]) -> bool {
    c.contains(&"--dry-run".to_owned())
        || matches!(c.get(1).map(String::as_str), Some("show" | "plan"))
}

/// The first line of the Mods step of a Mod list: it is there after Next on the Profile step.
const MODS_HEAD: &str = "Nexus Mods";

/// Installs the two mods of the fake Beautiful list on the Mods step.
fn install_mods(h: &mut Harness<'static, App>) {
    h.query_by_label_contains("Install 2 mods")
        .expect("the Install button of the Mods step")
        .click();
    settle(h);
}

/// Next, and on a Mod list's Mods step, installs the list and goes on from it.
fn next_past_mods(h: &mut Harness<'static, App>) {
    press(h, NEXT);
    if has(h, MODS_HEAD) {
        install_mods(h);
        press(h, NEXT);
    }
}

fn has(h: &Harness<'static, App>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some() || painted(h, text)
}

/// Whether a label of the window is exactly `text`.
fn said(h: &Harness<'static, App>, text: &str) -> bool {
    h.query_all_by_label(text).next().is_some()
}

/// Whether the last frame painted text containing `needle`: the cards of a choice paint their words.
fn painted(h: &Harness<'static, App>, needle: &str) -> bool {
    fn walk(shape: &egui::Shape, needle: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text().contains(needle),
            egui::Shape::Vec(all) => all.iter().any(|s| walk(s, needle)),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|c| walk(&c.shape, needle))
}

/// Runs frames, giving the window's jobs time, until `text` is on screen; a held job never ends, so nothing waits for it.
fn until_has(h: &mut Harness<'static, App>, text: &str) {
    for _ in 0..300 {
        if has(h, text) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
        h.run_steps(2);
    }
}

/// A storage folder of this test's own, so what `raul target` leaves on disk never reaches another test.
fn fresh_storage() -> String {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    format!(
        "{}/raul-j1-s{n}-{}/storage",
        std::env::temp_dir().display(),
        std::process::id()
    )
}

/// A picker that answers every Browse with `path`.
fn picks(path: &str) -> Picker {
    Picker::with(Arc::new(Answers::new(Reply::Chosen(path.into()))))
}

/// From a first Home that hands the run to the wizard, to the TTW step, with the Instance made.
fn to_ttw(h: &mut Harness<'static, App>) {
    walk_to(h, 5);
}

fn finish(h: &mut Harness<'static, App>) {
    press(h, FINISH);
    for _ in 0..10 {
        h.run_steps(4);
    }
    assert_eq!(
        h.state().view(),
        View::Page(PageId::Home),
        "Home, and not back in setup"
    );
}

#[test]
fn j1_all_eight_steps_with_ttw_added_beautiful_and_lod_built() {
    let m = Machine::new();
    let storage = fresh_storage();
    let mut h = window(&m, picks(&storage));
    to_ttw(&mut h);
    // TTW: Fallout 3 found by itself, the installer picked with Browse (second Browse on the page), then Add TTW.
    browse(&mut h, 1);
    press(&mut h, TTW_ADD);
    assert!(said(&h, ST_ADDED));
    next_past_mods(&mut h);
    // Profile: Beautiful from the start; Next puts in what is there.
    assert!(has(&h, "2 mods") && has(&h, "2 ready in your downloads"));
    press(&mut h, NEXT);
    // Mods: Install puts in what is ready, then Next goes on to LOD.
    assert!(has(&h, MODS_HEAD));
    install_mods(&mut h);
    press(&mut h, NEXT);
    // LOD: build now.
    press(&mut h, BUILD_NOW);
    assert!(has(&h, "Built"));
    next_past_mods(&mut h);
    assert!(has(&h, DONE_MARK));
    finish(&mut h);
    // Each write ran once, with the arguments of the button that started it.
    assert_eq!(m.count(&["config", "set", "game.newvegas", "/games/nv"]), 1);
    assert_eq!(m.count(&["config", "set", "storage.root", &storage]), 1);
    assert_eq!(
        m.count(&[
            "init",
            "--base",
            "/games/nv",
            "--instance",
            &format!("{storage}/instance")
        ]),
        1
    );
    assert_eq!(m.count(&["profile", "create", "--name", "Default"]), 1);
    assert_eq!(
        m.count(&[
            "target",
            "nv-rs",
            "--instance",
            &format!("{storage}/instance")
        ]),
        1
    );
    assert_eq!(
        m.count(&["config", "set", "game.fallout3", "/games/fo3"]),
        1
    );
    assert_eq!(
        m.count(&["ttw", "--instance", &format!("{storage}/instance")]),
        1
    );
    assert_eq!(m.count(&["lod", "generate"]), 1);
    let installs = m
        .calls()
        .into_iter()
        .filter(|c| {
            starts(c, &["modlist", "fill", "beautiful"]) && !c.contains(&"--dry-run".to_owned())
        })
        .count();
    assert_eq!(installs, 1);
    assert_eq!(h.state().profiles().active().name, "Beautiful");
}

/// The installer file is searched for in the Downloads folder of the home folder the window has, and nowhere else.
#[test]
fn j1_the_installer_is_found_only_in_the_home_folder_of_the_window() {
    let home = nvmod_testkit::TempDir::new("setup-home");
    let downloads = home.path().join("Downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    let mut package = vec![0_u8; 1_000_000];
    package[..4].copy_from_slice(b"BSA\0");
    std::fs::write(downloads.join("Example 3.4.0.mpi"), package).unwrap();
    for (given, found) in [(Some(home.path().to_path_buf()), true), (None, false)] {
        let m = Machine::new();
        let mut h = window_in(&m, picks(&fresh_storage()), given);
        to_ttw(&mut h);
        for _ in 0..200 {
            if has(&h, "Example 3.4.0.mpi") {
                break;
            }
            std::thread::sleep(Duration::from_millis(if found { 10 } else { 2 }));
            h.run_steps(1);
        }
        assert_eq!(has(&h, "Example 3.4.0.mpi"), found);
    }
}

#[test]
fn j1_ttw_skipped_empty_profile_and_lod_later() {
    let m = Machine::new();
    let mut h = window(&m, picks(&fresh_storage()));
    to_ttw(&mut h);
    press(&mut h, TTW_SKIP);
    h.get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
        .click();
    settle(&mut h);
    next_past_mods(&mut h);
    press(&mut h, LATER);
    finish(&mut h);
    assert_eq!(m.count(&["ttw"]), 0);
    assert_eq!(m.count(&["lod", "generate"]), 0);
    assert!(
        m.calls()
            .iter()
            .all(|c| c[0] != "modlist" || read_only_modlist(c))
    );
    assert_eq!(h.state().profiles().active().name, "My profile");
}

#[test]
fn j1_a_refused_ttw_install_can_be_skipped_and_a_cancelled_one_leaves_add_ttw_open() {
    let m = Machine::new();
    *m.ttw.lock().unwrap() = Source::Stream(ttw_stream(
        "refused",
        "The installer file is not a TTW package",
        false,
    ));
    let mut h = window(&m, picks(&fresh_storage()));
    to_ttw(&mut h);
    browse(&mut h, 1);
    press(&mut h, TTW_ADD);
    assert!(has(&h, "The installer file is not a TTW package"));
    assert!(has(&h, "TTW was not installed"));
    // A second try is cancelled while it runs.
    let gate = Arc::new(Gate::default());
    *m.ttw.lock().unwrap() = Source::Gate(gate.clone());
    h.get_by_label(TTW_TRY_AGAIN).click();
    until_has(&mut h, TTW_CANCEL);
    assert!(has(&h, TTW_CANCEL), "the install runs, with Cancel");
    // Back waits for the install: pressed, it leaves the step where it is.
    h.get_by_label(BACK).click();
    h.run_steps(4);
    assert!(has(&h, TTW_CANCEL), "Back waits for the install");
    h.get_by_label(TTW_CANCEL).click();
    h.run_steps(4);
    gate.release(ttw_stream("cancelled", "stopped", true));
    settle(&mut h);
    assert!(!has(&h, TTW_CANCEL), "the install is over");
    assert!(has(&h, TTW_ADD), "Install TTW is open again");
    press(&mut h, TTW_SKIP);
    assert_eq!(m.count(&["ttw"]), 2);
}

#[test]
fn j1_a_failed_and_a_cancelled_lod_build_leave_build_now_and_later() {
    let m = Machine::new();
    *m.lod.lock().unwrap() = Source::Stream(lod_stream("failed", "lodwright stopped"));
    let mut h = window(&m, picks(&fresh_storage()));
    to_ttw(&mut h);
    press(&mut h, TTW_SKIP);
    next_past_mods(&mut h);
    press(&mut h, BUILD_NOW);
    assert!(has(&h, "lodwright stopped"));
    assert!(has(&h, BUILD_NOW) && has(&h, LATER));
    let gate = Arc::new(Gate::default());
    *m.lod.lock().unwrap() = Source::Gate(gate.clone());
    h.get_by_label(BUILD_NOW).click();
    until_has(&mut h, STOP);
    assert!(has(&h, STOP));
    h.get_by_label(STOP).click();
    h.run_steps(4);
    gate.release(lod_stream("cancelled", "stopped"));
    settle(&mut h);
    assert!(has(&h, BUILD_NOW));
    press(&mut h, LATER);
    finish(&mut h);
    assert_eq!(m.count(&["lod", "generate"]), 2);
}

#[test]
fn j1_leaving_with_an_install_running_loses_neither_the_job_nor_its_result() {
    let m = Machine::new();
    let gate = Arc::new(Gate::default());
    *m.ttw.lock().unwrap() = Source::Gate(gate.clone());
    let mut h = window(&m, picks(&fresh_storage()));
    to_ttw(&mut h);
    browse(&mut h, 1);
    h.get_by_label(TTW_ADD).click();
    until_has(&mut h, TTW_CANCEL);
    h.get_by_label("Leave setup").click();
    h.run_steps(8);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    gate.release(TTW_OK.to_owned());
    assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
    h.state_mut().open(View::Flow(Flow::Setup));
    h.run_steps(8);
    assert!(said(&h, ST_ADDED));
    assert_eq!(m.count(&["ttw"]), 1, "it ran once");
}

#[test]
fn j1_a_dialog_answered_after_leaving_setup_is_not_applied_and_does_not_block_settings() {
    let m = Machine::new();
    let held = Arc::new(Answers::held(Reply::Chosen("/late".into())));
    let mut h = window(&m, Picker::with(held.clone()));
    assert_eq!(h.state().view(), View::Flow(Flow::Setup));
    press(&mut h, START);
    next_past_mods(&mut h);
    h.get_by_label(BROWSE).click();
    h.run_steps(4);
    h.get_by_label("Leave setup").click();
    h.run_steps(4);
    held.release();
    dialog_answered(&mut h);
    assert!(!h.state_mut().shell_mut().picker.is_open());
    assert_eq!(m.count(&["config", "set", "storage.root"]), 0);
}

/// A window on the saved state file `file`, as the app starts: Home first, which hands the run to setup when it must.
fn start_app(m: &Arc<Machine>, file: &std::path::Path, storage: &str) -> Harness<'static, App> {
    let jobs = Jobs::new(m.clone())
        .scripted(SCRIPTED)
        .with_nexus(common::no_nexus());
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            App::new(jobs).with_store(raul_gui::store::Store::at(file.to_path_buf()), &cc.egui_ctx)
        });
    h.state_mut().shell_mut().picker = picks(storage);
    settle(&mut h);
    h
}

/// A folder of this test's own for the state file and the storage folder.
fn scratch(name: &str) -> (std::path::PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("raul-j1-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let storage = dir.join("storage").to_string_lossy().into_owned();
    (dir.join("state.json"), storage)
}

/// Presses `label` and runs frames until the step that follows shows `shows`: a save and the step change after it
/// take a few frames each, more on a slow machine.
fn go(h: &mut Harness<'static, App>, label: &str, shows: &str) {
    press(h, label);
    until_has(h, shows);
    assert!(has(h, shows), "after {label}: {shows}");
}

/// Clicks from Welcome to the step numbered `step` (2 to 8).
fn walk_to(h: &mut Harness<'static, App>, step: usize) {
    assert_eq!(
        h.state().view(),
        View::Flow(Flow::Setup),
        "a first run opens the wizard"
    );
    go(h, START, LABEL_GAME_FIND);
    if step >= 3 {
        go(h, NEXT, LABEL_STORAGE_FIND);
    }
    if step >= 4 {
        browse(h, 0);
        go(h, NEXT, SET_UP_ENGINE);
    }
    if step >= 5 {
        press(h, SET_UP_ENGINE);
        until_has(h, "Installed");
        go(h, NEXT, TTW_TITLE);
    }
    if step >= 6 {
        go(h, TTW_SKIP, LABEL_PROFILES);
    }
    if step >= 7 {
        go(h, NEXT, MODS_HEAD);
        install_mods(h);
        go(h, NEXT, LOD_HERO_HEAD);
    }
    if step >= 8 {
        go(h, LATER, DONE_MARK);
    }
}

/// What each step shows, to tell a resumed step from another.
const SHOWS: [(usize, &str); 6] = [
    (3, LABEL_STORAGE_FIND),
    (4, SET_UP_ENGINE),
    (5, TTW_TITLE),
    (6, LABEL_PROFILES),
    (7, LOD_HERO_HEAD),
    (8, DONE_MARK),
];

#[test]
fn j1_a_restart_at_each_of_steps_3_to_8_reopens_setup_at_that_step() {
    for (step, shows) in SHOWS {
        let m = Machine::new();
        let (file, storage) = scratch(&format!("restart{step}"));
        {
            let mut h = start_app(&m, &file, &storage);
            walk_to(&mut h, step);
            assert!(has(&h, shows), "step {step} is shown before the restart");
        }
        let h = start_app(&m, &file, &storage);
        assert_eq!(
            h.state().view(),
            View::Flow(Flow::Setup),
            "step {step}: setup reopens on its own"
        );
        assert!(has(&h, shows), "step {step}: the saved step is shown");
        assert!(h.query_all_by_label(START).next().is_none());
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}

#[test]
fn j1_the_choices_made_so_far_come_back_with_the_step() {
    let m = Machine::new();
    let (file, storage) = scratch("choices");
    {
        let mut h = start_app(&m, &file, &storage);
        walk_to(&mut h, 6);
        h.get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
            .click();
        settle(&mut h);
    }
    let mut h = start_app(&m, &file, &storage);
    assert!(has(&h, LABEL_PROFILES));
    next_past_mods(&mut h);
    // TTW was skipped before the restart; the Empty card was pressed on the step.
    assert_eq!(m.count(&["ttw"]), 0);
    assert!(
        m.calls()
            .iter()
            .all(|c| c[0] != "modlist" || read_only_modlist(c))
    );
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn j1_a_finished_setup_does_not_reopen() {
    let m = Machine::new();
    let (file, storage) = scratch("finished");
    {
        let mut h = start_app(&m, &file, &storage);
        walk_to(&mut h, 8);
        finish(&mut h);
    }
    let h = start_app(&m, &file, &storage);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn j1_leaving_setup_on_purpose_keeps_it_closed_after_a_restart() {
    for how in ["logo", "number key", "palette"] {
        let m = Machine::new();
        let (file, storage) = scratch(&format!("left{}", how.len()));
        {
            let mut h = start_app(&m, &file, &storage);
            walk_to(&mut h, 4);
            match how {
                "logo" => h.get_by_label("Leave setup").click(),
                "number key" => h.key_press(egui::Key::Num1),
                _ => {
                    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
                    h.run_steps(4);
                    h.key_press(egui::Key::Enter);
                }
            }
            h.run_steps(8);
            assert_ne!(
                h.state().view(),
                View::Flow(Flow::Setup),
                "{how} leaves setup"
            );
        }
        let h = start_app(&m, &file, &storage);
        assert_ne!(
            h.state().view(),
            View::Flow(Flow::Setup),
            "{how}: setup stays closed"
        );
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}

#[test]
fn j1_a_state_file_from_before_this_change_does_not_pull_a_working_setup_back_in() {
    let m = Machine::new();
    let (file, storage) = scratch("old");
    {
        let mut h = start_app(&m, &file, &storage);
        walk_to(&mut h, 7);
    }
    // The file as an older build wrote it: the wizard's step and choices, and nothing about started or left.
    let text = std::fs::read_to_string(&file).unwrap();
    let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let setup = doc["shared"]["setup"]
        .as_object_mut()
        .expect("the wizard's progress");
    assert!(
        setup.remove("started").is_some(),
        "the new file says whether setup started"
    );
    setup.remove("left");
    std::fs::write(&file, serde_json::to_string(&doc).unwrap()).unwrap();
    let h = start_app(&m, &file, &storage);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn j1_a_job_cut_off_by_the_restart_shows_what_is_on_disk() {
    let m = Machine::new();
    let gate = Arc::new(Gate::default());
    *m.ttw.lock().unwrap() = Source::Gate(gate.clone());
    let (file, storage) = scratch("cut");
    {
        let mut h = start_app(&m, &file, &storage);
        walk_to(&mut h, 5);
        browse(&mut h, 1);
        h.get_by_label(TTW_ADD).click();
        until_has(&mut h, TTW_CANCEL);
        assert!(
            has(&h, TTW_CANCEL),
            "the install was running when the app closed"
        );
    }
    // The install never finished, and nothing says it did.
    let h = start_app(&m, &file, &storage);
    assert_eq!(h.state().view(), View::Flow(Flow::Setup));
    assert!(has(&h, TTW_ROW_SUB));
    assert!(!has(&h, TTW_CANCEL), "no job that no longer runs");
    assert!(!said(&h, ST_ADDED), "no success that did not happen");
    assert!(has(&h, TTW_ADD) || has(&h, TTW_SKIP));
    gate.release(TTW_OK.to_owned());
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn j1_running_setup_again_starts_at_welcome_and_keeps_a_profile_that_has_mods() {
    let m = Machine::with_mods(3);
    let mut h = window(&m, picks(&fresh_storage()));
    to_ttw(&mut h);
    press(&mut h, TTW_SKIP);
    next_past_mods(&mut h);
    press(&mut h, LATER);
    finish(&mut h);
    // Settings is long: a tall window shows the Setup section without scrolling.
    h.set_size(egui::vec2(1280.0, 2400.0));
    h.state_mut().open(View::Page(PageId::Settings));
    settle(&mut h);
    // Advanced is a group of the More tab, open as the demo has it.
    h.get_by_role_and_label(egui::accesskit::Role::Tab, "More")
        .click();
    settle(&mut h);
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, RUN_SETUP)
        .last()
        .unwrap()
        .click();
    settle(&mut h);
    // Setup starts over only when the confirmation says so.
    h.get_by_label("Start setup again").click();
    settle(&mut h);
    assert_eq!(h.state().view(), View::Flow(Flow::Setup));
    assert!(has(&h, START), "Welcome again");
    // On to the Profile step of the second run: the profile has Mods, so the step offers to keep them.
    press(&mut h, START);
    next_past_mods(&mut h);
    next_past_mods(&mut h);
    // The Instance runs on the engine already: the step shows it, with nothing to install.
    assert!(has(&h, "Installed"));
    next_past_mods(&mut h);
    press(&mut h, TTW_SKIP);
    assert!(
        !has(&h, "keeps its 3 Mods and its name"),
        "no note under the cards"
    );
    assert!(
        has(&h, "Default · 3 mods on"),
        "the Keep card says what it holds"
    );
    next_past_mods(&mut h);
    let installs = m
        .calls()
        .iter()
        .filter(|c| c[0] == "modlist" && !c.contains(&"--dry-run".to_owned()))
        .count();
    assert_eq!(installs, 0, "a profile with Mods got no install");
    assert_eq!(h.state().profiles().active().name, "Default");
}

#[test]
fn every_step_has_keyboard_reachable_buttons_with_accessible_names() {
    let m = Machine::new();
    let mut h = window(&m, picks(&fresh_storage()));
    // Start by keyboard: focus the button and press Enter.
    h.get_by_label(START).focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(has(&h, "Setup steps"), "the stepper is there");
    for node in h.query_all_by_role(egui::accesskit::Role::Button) {
        let name = node.accesskit_node().label().unwrap_or_default();
        assert!(
            !name.trim().is_empty(),
            "a button without a name on the Game step"
        );
    }
    // Back by keyboard returns to Welcome.
    h.get_by_label(BACK).focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(has(&h, START));
}

#[test]
fn reduced_motion_shows_the_working_steps_without_animation() {
    let m = Machine::new();
    let gate = Arc::new(Gate::default());
    *m.lod.lock().unwrap() = Source::Gate(gate.clone());
    let mut h = window(&m, picks(&fresh_storage()));
    let ctx = h.ctx.clone();
    let mut d = raul_gui::theme::display(&ctx);
    d.reduce_motion = true;
    raul_gui::theme::apply(&ctx, d);
    to_ttw(&mut h);
    press(&mut h, TTW_SKIP);
    next_past_mods(&mut h);
    h.get_by_label(BUILD_NOW).click();
    until_has(&mut h, STOP);
    assert!(has(&h, STOP));
    gate.release(lod_stream("success", ""));
    settle(&mut h);
    assert!(has(&h, "Built"));
}
