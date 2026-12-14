// SPDX-License-Identifier: GPL-3.0-only
//! The Versions page's flows through the `raul versions` commands it starts: make a version current (Revert, Use),
//! delete one (asked first, and only when confirmed) and create one under a typed name, and save or discard the
//! changes. A recording stand-in for `raul` answers each command, so the test reads what the page asks for.
//!
//! The shell reads the versions itself too, so the changes bar is true on every page: the tests at the end give it an
//! Instance, a write and a new Instance, and check when it reads and when it leaves the open dialog alone.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_model::pages::profile_versions::parse_list;
use raul_ui_model::pages::{Flow, PageId, View};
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
    fixture_app("changed")
}

/// The page's fixture `name`, its Instance set, and the recorder behind its jobs.
fn fixture_app(name: &str) -> (App, Arc<Recorder>) {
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
        .find(|f| f.name == name && f.page.view().slug() == "profile-versions")
        .unwrap_or_else(|| panic!("the Versions page has a {name} fixture"));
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
    h.get_by_label("Restore").click();
    h.run_steps(4);
    assert!(
        recorder.versions("revert").is_empty(),
        "nothing runs before the dialog is answered"
    );
    // The row's button and the dialog's: the dialog is drawn last.
    h.get_all_by_label("Restore")
        .last()
        .expect("the dialog's button")
        .click();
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
    h.get_by_label("More: First version").click();
    h.run_steps(3);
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
    h.get_by_label("More: First version").click();
    h.run_steps(3);
    h.get_by_label("Delete version…").click();
    h.run_steps(4);
    // The dialog says what it frees and what goes, and the person confirms.
    h.get_by_label("Deleted");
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
    h.get_all_by_label("View changes")
        .next()
        .expect("a View changes button")
        .click();
    h.run_steps(4);
    h.get_by_label("Create new version…").click();
    h.run_steps(4);
    // The page's search field and the dialog's name field: the dialog is drawn last.
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .last()
        .expect("the name field")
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
    h.get_all_by_label("View changes")
        .next()
        .expect("a View changes button")
        .click();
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
    h.get_all_by_label("View changes")
        .next()
        .expect("a View changes button")
        .click();
    h.run_steps(4);
    h.get_by_label("Discard all").click();
    settle(&mut h);
    assert_eq!(
        recorder.versions("discard"),
        vec![vec!["--instance".to_owned(), INSTANCE.to_owned()]]
    );
}

#[test]
fn the_page_offers_a_new_version_from_its_own_button() {
    let (app, _) = fixture_app("versions");
    let mut h = harness(app);
    h.run_steps(6);
    h.get_by_label(raul_gui::pages::profile_versions::CREATE_VERSION)
        .click();
    h.run_steps(6);
    let title = raul_gui::changes::NAME_TITLE;
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, title)
            .is_some(),
        "the name step shows"
    );
    let shell = h.state_mut().shell_mut();
    let unsaved = shell.unsaved.clone().expect("the name step opens");
    assert!(unsaved.dialog_open(), "the name step is the open dialog");
    assert_eq!(unsaved.version, "Wasteland Flora Overhaul enabled");
}

// ---- What the changes bar shows for a list the page did not read itself (`bar_of` and `offer`). ----

/// The two versions with "Second" renamed "Third" and another change since: what a later read says.
const LIST_AFTER: &str = r#"{"ok":true,"profile":"Beautiful",
    "current":{"id":"c","name":"Third","saved_at":1794657800,"signature":"s3","bytes":5000,"stable":false,"mods":1,"enabled":1,"plugins":1,"tale":false},
    "changed":true,"differences":[{"path":"modlist.txt","kind":"changed"}],
    "versions":[{"id":"c","name":"Third","saved_at":1794657800,"signature":"s3","bytes":5000,"stable":false,"mods":1,"enabled":1,"plugins":1,"tale":false}],
    "current_contents":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":false}],"groups":[],"membership":[],"plugins":[],"tale":false},
    "live":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":true}],"groups":[],"membership":[],"plugins":[],"tale":false},
    "summary":"x"}"#;

/// The two versions with the Profile on its current one and nothing changed since.
const LIST_CLEAN: &str = r#"{"ok":true,"profile":"Beautiful",
    "current":{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":1,"enabled":1,"plugins":1,"tale":false},
    "changed":false,"differences":[],
    "versions":[
      {"id":"a","name":"First","saved_at":1794657600,"signature":"s1","bytes":5000,"stable":false,"mods":1,"enabled":1,"plugins":1,"tale":false},
      {"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":1,"enabled":1,"plugins":1,"tale":false}],
    "current_contents":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":false}],"groups":[],"membership":[],"plugins":[],"tale":false},
    "live":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":false}],"groups":[],"membership":[],"plugins":[],"tale":false},
    "summary":"x"}"#;

/// A Profile with no version yet that holds one enabled mod.
const LIST_FIRST: &str = r#"{"ok":true,"profile":"Beautiful","current":null,"changed":true,"differences":[],
    "versions":[],"current_contents":null,
    "live":{"mods":[{"name":"Wasteland Flora Overhaul","enabled":true}],"groups":[],"membership":[],"plugins":[],"tale":false},
    "summary":"x"}"#;

/// The same Profile before its first version, holding nothing at all.
const LIST_EMPTY: &str = r#"{"ok":true,"profile":"Beautiful","current":null,"changed":null,"differences":[],
    "versions":[],"current_contents":null,
    "live":{"mods":[],"groups":[],"membership":[],"plugins":[],"tale":false},
    "summary":"x"}"#;

#[test]
fn a_profile_on_its_version_with_nothing_changed_shows_no_bar() {
    let listed = parse_list(LIST_CLEAN).expect("a list");
    let bar = raul_gui::pages::profile_versions::bar_of(&listed);
    assert!(bar.is_none(), "nothing changed since the current version");
}

#[test]
fn a_profile_with_no_version_yet_is_offered_its_first_when_it_holds_anything() {
    let listed = parse_list(LIST_FIRST).expect("a list");
    let offered = raul_gui::pages::profile_versions::bar_of(&listed);
    let offered = offered.expect("the bar offers the first version");
    assert_eq!(offered.version, "", "there is no version to save to");
    assert_eq!(offered.profile, "Beautiful");
    assert_eq!(offered.versions, Vec::<String>::new());
    assert!(offered.real, "the changes are the Profile's real ones");
    assert!(!offered.dialog_open(), "the bar alone opens no dialog");
}

#[test]
fn a_profile_with_no_version_and_nothing_to_save_shows_no_bar() {
    let listed = parse_list(LIST_EMPTY).expect("a list");
    let bar = raul_gui::pages::profile_versions::bar_of(&listed);
    assert!(bar.is_none(), "there is nothing to offer it yet");
}

#[test]
fn a_list_without_what_the_profile_holds_shows_no_bar() {
    let text = r#"{"ok":true,"profile":"Beautiful","current":null,"versions":[]}"#;
    let listed = parse_list(text).expect("a list");
    let bar = raul_gui::pages::profile_versions::bar_of(&listed);
    assert!(bar.is_none(), "no live profile, no bar");
}

#[test]
fn the_offer_of_an_unchanged_profile_names_its_current_version() {
    let listed = parse_list(LIST_CLEAN).expect("a list");
    let offered = raul_gui::pages::profile_versions::offer(&listed);
    assert_eq!(offered.version, "Second");
    assert_eq!(offered.profile, "Beautiful");
    assert_eq!(offered.versions, ["First", "Second"]);
    assert!(offered.real);
}

// ---- The shell's own read of the versions (`VersionsWatch`): the changes bar follows the Profile everywhere. ----

/// The commands the tests script, so a job the window would run in process in the person's own folders goes through
/// the watch instead.
const SCRIPTED: &[&str] = &[
    "config-list",
    "config-get",
    "config-set",
    "config-unset",
    "doctor",
    "version",
    "detect",
    "update-check",
    "update-status",
    "update-download",
    "update-install",
    "update-rollback",
    "mods-list",
    "plugins-list",
    "versions-list",
    "versions-save",
    "versions-update",
    "versions-revert",
    "versions-discard",
    "versions-delete",
];

/// A configuration document naming `instance`, or none, as `raul config list` and `raul config get` print it.
fn config_doc(instance: Option<&str>) -> String {
    serde_json::json!({
        "schema_version": 1,
        "contract": "raul-config",
        "file": "/synthetic/config.toml",
        "entries": [{ "key": "instance", "value": instance, "read_only": true }],
        "error": null,
    })
    .to_string()
}

/// What the shell asks: it answers `raul versions list` with the document and the exit code it holds, `raul config`
/// with [`config_doc`], and every other command with an empty document, recording every call.
struct Watch {
    calls: Mutex<Vec<Vec<String>>>,
    /// The answer of `raul versions list`: its exit code and its document.
    list: Mutex<(i64, String)>,
    /// The Instance [`config_doc`] names; `None` when the configuration names none.
    instance: Option<String>,
}

impl Watch {
    /// A watch whose configuration names `instance` and whose `raul versions list` answers `list`.
    fn new(instance: Option<&str>, list: &str) -> Watch {
        Watch {
            calls: Mutex::new(Vec::new()),
            list: Mutex::new((0, list.to_owned())),
            instance: instance.map(str::to_owned),
        }
    }

    /// Makes `raul versions list` end with exit 1 and no document.
    fn fails(&self) {
        *self.list.lock().expect("the watch is not poisoned") = (1, "{}".to_owned());
    }

    /// Makes `raul versions list` answer `list` from now on.
    fn reads(&self, list: &str) {
        *self.list.lock().expect("the watch is not poisoned") = (0, list.to_owned());
    }

    /// The Instance each `raul versions list` call names, oldest call first.
    fn lists_for(&self) -> Vec<String> {
        self.calls
            .lock()
            .expect("the watch is not poisoned")
            .iter()
            .filter(|c| c.first().map(String::as_str) == Some("versions"))
            .filter(|c| c.get(1).map(String::as_str) == Some("list"))
            .filter_map(|c| {
                let at = c.iter().position(|w| w == "--instance")?;
                c.get(at + 1).cloned()
            })
            .collect()
    }
}

impl Exec for Watch {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls
            .lock()
            .expect("the watch is not poisoned")
            .push(args.to_vec());
        let first = args.first().map(String::as_str);
        let second = args.get(1).map(String::as_str);
        if first == Some("versions") && second == Some("list") {
            let (code, stdout) = self.list.lock().expect("the watch is not poisoned").clone();
            return Ok(Output {
                code: Some(code),
                stdout,
                stderr: String::new(),
            });
        }
        let stdout = if first == Some("versions") {
            r#"{"ok":true,"summary":"Done."}"#.to_owned()
        } else if first == Some("config") {
            config_doc(self.instance.as_deref())
        } else {
            "{}".to_owned()
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

/// `watch` as the jobs take it. [`Jobs::new`] wants a shared trait object, so a bare `Arc::clone` there would take its
/// type from the one `Jobs::new` asks for; naming the watch on the clone lets it be made first and then widened.
fn exec_of(watch: &Arc<Watch>) -> Arc<dyn Exec + Send + Sync> {
    Arc::<Watch>::clone(watch)
}

/// The window on Home of a machine that has left setup, with `instance` already known (or not) and `watch` behind its
/// jobs.
fn watched(watch: &Arc<Watch>, instance: Option<&str>) -> App {
    let mut app = App::new(Jobs::new(exec_of(watch)).scripted(SCRIPTED));
    app.shell_mut().setup = raul_gui::pages::SetupOffer::Left;
    app.shell_mut().instance = instance.map(str::to_owned);
    app.open(View::Page(PageId::Home));
    app
}

/// Lets the reads chain: each answer starts the next one, so wait for the jobs and draw until none is left.
fn read_through(h: &mut Harness<'_, App>) {
    let timeout = Duration::from_secs(10);
    for _ in 0..4 {
        h.run_steps(6);
        assert!(h.state_mut().wait_for_jobs(timeout), "the reads ended");
    }
    h.run_steps(6);
}

#[test]
fn the_shell_reads_the_versions_once_the_instance_is_known() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    let mut h = harness(watched(&watch, None));
    read_through(&mut h);
    // `raul config get instance` named the Instance, and the shell read the versions for it once.
    let view_changes = raul_gui::changes::VIEW;
    assert!(h.query_by_label(view_changes).is_some(), "the bar shows");
    let shell = h.state_mut().shell_mut();
    assert_eq!(shell.instance.as_deref(), Some(INSTANCE));
    let bar = shell.unsaved.clone().expect("the bar shows");
    assert_eq!(bar.version, "Second");
    assert_eq!(bar.profile, "Beautiful");
    assert!(bar.real, "the changes are the Profile's real ones");
    assert_eq!(watch.lists_for(), [INSTANCE]);
}

#[test]
fn a_read_that_fails_leaves_the_bar_off() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    watch.fails();
    let mut h = harness(watched(&watch, None));
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE]);
    let shell = h.state_mut().shell_mut();
    assert!(shell.unsaved.is_none(), "exit 1 says nothing");
}

#[test]
fn the_shell_reads_no_versions_before_an_instance_is_known() {
    let watch = Arc::new(Watch::new(None, LIST));
    let mut h = harness(watched(&watch, None));
    read_through(&mut h);
    let shell = h.state_mut().shell_mut();
    assert!(shell.instance.is_none(), "the configuration names none");
    assert_eq!(watch.lists_for(), Vec::<String>::new());
}

#[test]
fn the_shell_reads_no_versions_while_setup_is_shown() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    let mut app = App::new(Jobs::new(exec_of(&watch)).scripted(SCRIPTED));
    app.shell_mut().instance = Some(INSTANCE.to_owned());
    app.open(View::Flow(Flow::Setup));
    let mut h = harness(app);
    h.run_steps(6);
    assert!(h.state_mut().wait_for_jobs(Duration::from_secs(10)));
    h.run_steps(6);
    assert_eq!(watch.lists_for(), Vec::<String>::new());
}

#[test]
fn a_write_makes_the_shell_read_the_versions_again() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    let mut h = harness(watched(&watch, Some(INSTANCE)));
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE]);
    // A change of the Profile is a writing job: the shell reads the Profile again once that job ended.
    let command = raul_ui_service::registry::command("versions-update");
    let update = command.expect("the update command is registered");
    let rest = vec!["--instance".to_owned(), INSTANCE.to_owned()];
    let app = h.state_mut();
    app.start_job(update, rest).expect("the write starts");
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE, INSTANCE]);
}

#[test]
fn a_new_instance_makes_the_shell_read_the_versions_again() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    let mut h = harness(watched(&watch, Some(INSTANCE)));
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE]);
    let second = "/synthetic/second/instance";
    h.state_mut().shell_mut().instance = Some(second.to_owned());
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE, second]);
}

#[test]
fn a_read_never_replaces_the_dialog_under_the_person() {
    let watch = Arc::new(Watch::new(Some(INSTANCE), LIST));
    let mut h = harness(watched(&watch, Some(INSTANCE)));
    read_through(&mut h);
    let shell = h.state_mut().shell_mut();
    shell.unsaved.as_mut().expect("the bar shows").open_list();
    // The Profile changed again behind the dialog: the read the write starts keeps what the person is reading.
    watch.reads(LIST_AFTER);
    let command = raul_ui_service::registry::command("versions-update");
    let update = command.expect("the update command is registered");
    let rest = vec!["--instance".to_owned(), INSTANCE.to_owned()];
    let app = h.state_mut();
    app.start_job(update, rest).expect("the write starts");
    read_through(&mut h);
    assert_eq!(watch.lists_for(), [INSTANCE, INSTANCE]);
    let shell = h.state_mut().shell_mut();
    let bar = shell.unsaved.clone().expect("the dialog stays");
    assert_eq!(bar.version, "Second", "the dialog is not replaced");
    assert!(bar.dialog_open(), "the list step is still open");
}

/// Answers like [`Recorder`], but a save takes a while and the list holds the version it saved once it has.
#[derive(Default)]
struct SlowSave {
    saved: Mutex<Option<String>>,
}

impl Exec for SlowSave {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        let verb = (
            args.first().map(String::as_str),
            args.get(1).map(String::as_str),
        );
        let stdout = match verb {
            (Some("versions"), Some("save")) => {
                std::thread::sleep(Duration::from_millis(400));
                *self.saved.lock().expect("not poisoned") = args.get(2).cloned();
                r#"{"ok":true,"summary":"Saved."}"#.to_owned()
            }
            (Some("versions"), Some("list")) => match self.saved.lock().expect("not poisoned").clone() {
                Some(name) => LIST.replace(
                    r#"{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false}],"#,
                    &format!(
                        r#"{{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false}},{{"id":"c","name":"{name}","saved_at":1794657800,"signature":"s3","bytes":1000,"stable":false,"mods":2,"enabled":2,"plugins":14,"tale":false}}],"#
                    ),
                ),
                None => LIST.to_owned(),
            },
            (Some("versions"), Some(_)) => r#"{"ok":true,"summary":"Done."}"#.to_owned(),
            _ => "{}".to_owned(),
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

#[test]
fn a_version_saved_from_the_bar_shows_on_the_page_at_once() {
    let exec = Arc::new(SlowSave::default());
    let jobs = Jobs::new(exec.clone()).scripted(&[
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
    ]);
    let mut fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.name == "changed" && f.page.view().slug() == "profile-versions")
        .expect("the changed fixture");
    fixture.shell.instance = Some(INSTANCE.to_owned());
    let mut h = harness(App::fixture(fixture, jobs));
    h.run_steps(6);
    assert!(h.query_by_label("Without flora").is_none());
    h.get_all_by_label("View changes")
        .next()
        .expect("a View changes button")
        .click();
    h.run_steps(4);
    h.get_by_label("Create new version…").click();
    h.run_steps(4);
    // The page's search field and the dialog's name field: the dialog is drawn last.
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .last()
        .expect("the name field")
        .type_text("Without flora");
    h.run_steps(4);
    h.get_by_label("Create").click();
    // The save runs while the page stays open: no page switch, only frames.
    for _ in 0..4 {
        settle(&mut h);
    }
    assert!(
        h.query_by_label("Without flora").is_some(),
        "the new version is on the page once the save ends"
    );
}
