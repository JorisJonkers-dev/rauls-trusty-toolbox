// SPDX-License-Identifier: GPL-3.0-only
//! The Versions page's flows through the `raul versions` commands it starts: make a version current (Revert, Use),
//! delete one (asked first, and only when confirmed) and create one under a typed name, and save or discard the
//! changes. A recording stand-in for `raul` answers each command, so the test reads what the page asks for.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const INSTANCE: &str = "/synthetic/instance";

/// Two versions, the second one current, with Tougher Traders switched on since and Wasteland Flora Overhaul off.
const LIST: &str = r#"{"ok":true,"profile":"Beautiful",
    "current":{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false},
    "changed":true,"differences":[{"path":"modlist.txt","kind":"changed"}],
    "versions":[
      {"id":"a","name":"First version","saved_at":1794657600,"signature":"s1","bytes":5000,"stable":false,"mods":2,"enabled":2,"plugins":14,"tale":false},
      {"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false}],
    "current_contents":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":false},{"name":"Tougher Traders","enabled":false}],
      "groups":[{"id":"ug","name":"Ungrouped"}],"membership":[],"plugins":[["Fallout3.esm",true]],"tale":false},
    "live":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":true},{"name":"Tougher Traders","enabled":true}],
      "groups":[{"id":"ug","name":"Ungrouped"}],"membership":[],"plugins":[["Fallout3.esm",true]],"tale":false},
    "summary":"x"}"#;

/// Records every command the page starts and answers it: the list with [`LIST`], a change with a summary.
#[derive(Default)]
struct Recorder {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Recorder {
    /// The arguments after `verb` of each `raul versions <verb>` call.
    fn versions(&self, verb: &str) -> Vec<Vec<String>> {
        self.calls
            .lock()
            .expect("the recorder is not poisoned")
            .iter()
            .filter(|c| c.first().map(String::as_str) == Some("versions"))
            .filter(|c| c.get(1).map(String::as_str) == Some(verb))
            .map(|c| words_of(&c[2..]))
            .collect()
    }
}

impl Exec for Recorder {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls
            .lock()
            .expect("the recorder is not poisoned")
            .push(args.to_vec());
        let stdout = match args.get(1).map(String::as_str) {
            Some("list") if args.first().map(String::as_str) == Some("versions") => LIST.to_owned(),
            Some(_) if args.first().map(String::as_str) == Some("versions") => {
                r#"{"ok":true,"summary":"Done."}"#.to_owned()
            }
            _ => "{}".to_owned(),
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

/// The words a call carries after its verb, without the flags the runner adds (`--json`, and the Profile's name).
fn words_of(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => {}
            "--profile" => {
                rest.next();
            }
            _ => out.push(word.clone()),
        }
    }
    out
}

/// The page with the Profile on a changed version, its Instance set, and the recorder behind its jobs.
fn app() -> (App, Arc<Recorder>) {
    let recorder = Arc::new(Recorder::default());
    let jobs = Jobs::new(recorder.clone()).scripted(&[
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
        "update-check",
        "update-status",
        "update-download",
        "update-install",
        "update-rollback",
    ]);
    let mut fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.name == "changed" && f.page.view().slug() == "profile-versions")
        .expect("the Versions page has a changed fixture");
    fixture.shell.instance = Some(INSTANCE.to_owned());
    (App::fixture(fixture, jobs), recorder)
}

fn harness(app: App) -> Harness<'static, App> {
    // The name field of the name dialog has no accessible name yet (the dialog is shared by every page that names).
    Harness::builder()
        .with_accessibility_check(false)
        .with_size([1280.0, 720.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

/// Lets the jobs the page started finish and draws the frames that read their answers.
fn settle(h: &mut Harness<'_, App>) {
    // The click starts its job in the next frame, so draw first and then wait for the job it started.
    h.run_steps(6);
    h.state_mut().wait_for_jobs(Duration::from_secs(10));
    h.run_steps(6);
    h.run_steps(6);
}

#[test]
fn make_current_asks_first_and_then_runs_revert_on_that_version() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("Revert…").click();
    h.run_steps(4);
    assert!(
        recorder.versions("revert").is_empty(),
        "nothing runs before the dialog is answered"
    );
    h.get_by_label("Revert").click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("revert"),
        vec![vec![
            "a".to_owned(),
            "--instance".to_owned(),
            INSTANCE.to_owned()
        ]]
    );
}

#[test]
fn delete_asks_and_runs_nothing_when_cancelled() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("Delete version…").click();
    h.run_steps(4);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert_eq!(recorder.versions("delete"), Vec::<Vec<String>>::new());
}

#[test]
fn delete_runs_the_delete_once_confirmed() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("Delete version…").click();
    h.run_steps(4);
    h.get_by_label("Delete version").click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("delete"),
        vec![vec![
            "a".to_owned(),
            "--instance".to_owned(),
            INSTANCE.to_owned()
        ]]
    );
}

#[test]
fn create_saves_a_version_under_the_typed_name() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("View changes").click();
    h.run_steps(4);
    h.get_by_label("Create new version…").click();
    h.run_steps(4);
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text("Without flora");
    h.run_steps(4);
    h.get_by_label("Create").click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("save"),
        vec![vec![
            "Without flora".to_owned(),
            "--instance".to_owned(),
            INSTANCE.to_owned()
        ]]
    );
}

#[test]
fn the_changes_are_listed_mod_by_mod_and_saved_to_the_current_version() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("View changes").click();
    h.run_steps(4);
    h.get_by_label("Wasteland Flora Overhaul");
    h.get_by_label("Tougher Traders");
    h.get_by_label("Save to Wasteland Flora Overhaul enabled")
        .click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("update"),
        vec![vec!["--instance".to_owned(), INSTANCE.to_owned()]]
    );
}

#[test]
fn discard_all_drops_the_changes_since_the_current_version() {
    let (app, recorder) = app();
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label("View changes").click();
    h.run_steps(4);
    h.get_by_label("Discard all").click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("discard"),
        vec![vec!["--instance".to_owned(), INSTANCE.to_owned()]]
    );
}
