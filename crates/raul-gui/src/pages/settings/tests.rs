// SPDX-License-Identifier: GPL-3.0-only
//! The Settings page: what it reads and saves through `raul`, what its rows and groups do, and the key it keeps for
//! Nexus Mods, run in a window of the new shell with a recording `raul`.

use super::*;
use crate::jobs::Jobs;
use crate::pages::folders;
use crate::pages::folders::{FOLDER_FNV, FOLDER_FO3};
use crate::pages::parts::nexus_row::{
    CHECK_NOW, FIELD as KEY_FIELD, MENU_TITLE, PREMIUM, SAVE as KEY_SAVE, SAVE_FILE, WHAT_OFFLINE,
    WHAT_REFUSED,
};
use crate::shell::App;
use crate::ui::folder::{BROWSE, FIND, OPEN, State as FolderState};
use crate::ui::status::Kind as StatusKind;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_testkit::{covers, ids};
use raul_ui_service::Exec;
use std::sync::{Arc, Mutex};

/// Answers `raul config set` as the contract does and records every command. The free space and the mod list
/// are answered too: the page surfaces a failed read of either (B30, B40), so the old silent failures would
/// change what its windows show.
#[derive(Default)]
struct Recording {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Exec for Recording {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        match args.first().map(String::as_str) {
            Some("space") => Ok(Output {
                code: Some(0),
                stdout: r#"{"free_bytes":142000000000}"#.to_owned(),
                stderr: String::new(),
            }),
            Some("mods") => Ok(Output {
                code: Some(0),
                stdout: r#"{"profile":"Default","mods":[]}"#.to_owned(),
                stderr: String::new(),
            }),
            _ => {
                let value = args.get(3).cloned().unwrap_or_default();
                Ok(Output {
                    code: Some(0),
                    stdout: format!(
                        r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"game.fallout3","value":"{value}","read_only":false}}],"error":null}}"#
                    ),
                    stderr: String::new(),
                })
            }
        }
    }
}

/// A keyring in memory; `broken` is a machine with no Secret Service.
#[derive(Default)]
struct Memory {
    value: Mutex<Option<String>>,
    broken: bool,
}

impl raul_core::nexus::KeyStore for Memory {
    fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
        if self.broken {
            return Err(raul_core::nexus::KeyError::Unavailable("no keyring".into()));
        }
        let value = self.value.lock().unwrap().clone();
        value.map(|t| raul_core::nexus::Secret::new(&t)).transpose()
    }
    fn set(&self, secret: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
        if self.broken {
            return Err(raul_core::nexus::KeyError::Unavailable("no keyring".into()));
        }
        *self.value.lock().unwrap() = Some(secret.expose().to_owned());
        Ok(())
    }
    fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
        *self.value.lock().unwrap() = None;
        Ok(())
    }
}

/// Nexus answering `validate` for a premium account.
struct Premium;

impl raul_core::nexus::Transport for Premium {
    fn send(
        &self,
        _: &raul_core::nexus::Request,
    ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
        Ok(raul_core::nexus::Response {
            status: 200,
            headers: Vec::new(),
            body: r#"{"user_id":7,"name":"Courier6","is_premium":true}"#.into(),
        })
    }
}

/// [`Premium`] that answers only once the test opens the gate, or after ten seconds.
struct Held(Arc<std::sync::atomic::AtomicBool>);

impl raul_core::nexus::Transport for Held {
    fn send(
        &self,
        request: &raul_core::nexus::Request,
    ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
        for _ in 0..2000 {
            if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Premium.send(request)
    }
}

/// Nexus answering `validate` with a refusal (B24: the key does not work).
struct Refused;

impl raul_core::nexus::Transport for Refused {
    fn send(
        &self,
        _: &raul_core::nexus::Request,
    ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
        Ok(raul_core::nexus::Response {
            status: 401,
            headers: Vec::new(),
            body: r#"{"message":"Invalid"}"#.into(),
        })
    }
}

/// Nexus that cannot be reached (B24: the check is not a success).
struct Down;

impl raul_core::nexus::Transport for Down {
    fn send(
        &self,
        _: &raul_core::nexus::Request,
    ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
        Err(raul_core::nexus::TransportError("no route to host".into()))
    }
}

const TYPED: &str = "typedKeyThatMustNeverShow42";

/// Answers `raul space`, `raul update auto` and `raul report bug` as the bug report and the free space need,
/// the mod list as an empty list, and any other command with the configuration document. `fail_space` makes the
/// free-space read fail (B30) and `mods_ok: false` makes the mod list unreadable (B40).
#[derive(Default)]
struct Reads {
    calls: Mutex<Vec<Vec<String>>>,
    fail_report: bool,
    fail_space: bool,
    mods_ok: bool,
}

impl Exec for Reads {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let first = args.first().map(String::as_str);
        let (code, stdout, stderr) = match first {
            Some("space") if self.fail_space => {
                (1, String::new(), "the folder could not be read".to_owned())
            }
            Some("space") => (0, r#"{"free_bytes":11000000000}"#.to_owned(), String::new()),
            Some("mods") if !self.mods_ok => (
                0,
                r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"error":null}"#
                    .to_owned(),
                String::new(),
            ),
            Some("mods") => (0, r#"{"profile":"Default","mods":[]}"#.to_owned(), String::new()),
            Some("update") => (0, "update check at start: on\n".to_owned(), String::new()),
            Some("report") if self.fail_report => (1, String::new(), "the folder is read only".to_owned()),
            Some("report") => (0, String::new(), String::new()),
            _ => (
                0,
                r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"error":null}"#
                    .to_owned(),
                String::new(),
            ),
        };
        Ok(Output {
            code: Some(code),
            stdout,
            stderr,
        })
    }
}

/// Answers `raul detect` slowly and everything else as [`Reads`] does.
struct SlowFind(Arc<Reads>);

impl Exec for SlowFind {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        if args.first().map(String::as_str) == Some("detect") {
            std::thread::sleep(std::time::Duration::from_millis(400));
            return Ok(Output {
                code: Some(1),
                stdout: String::new(),
                stderr: "no game found".to_owned(),
            });
        }
        self.0.run(args)
    }
}

/// Answers `raul report bug` slowly, so the Making state of the dialog can be seen and left.
struct SlowReport(Arc<Reads>);

impl Exec for SlowReport {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        if args.first().map(String::as_str) == Some("report") {
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
        self.0.run(args)
    }
}

/// The name of a folder with what it is for, as the field of its row is called.
fn named_field(name: &str, note: &str) -> String {
    format!("{name} · {note}")
}

/// The window on fixture `name`, reading through `exec` and answering the picker with `picker`.
fn window_on<E: Exec + 'static + Send + Sync>(
    name: &str,
    exec: &Arc<E>,
    picker: crate::picker::Picker,
    scripted: &'static [&'static str],
) -> Harness<'static, App> {
    let mut fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
    fixture.shell.picker = picker;
    let jobs = if scripted.is_empty() {
        Jobs::new(exec.clone())
    } else {
        Jobs::new(exec.clone()).scripted(scripted)
    };
    let app = App::fixture(fixture, jobs);
    let mut h = Harness::builder()
        .with_size([1280.0, 1800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(8);
    h
}

/// The window on fixture `name` with a recording `raul`.
fn window(name: &str) -> Harness<'static, App> {
    window_on(
        name,
        &Arc::new(Recording::default()),
        crate::picker::Picker::default(),
        &[],
    )
}

/// The `full` fixture on a window of its own, reading through `exec` and answering the picker with `picker`.
fn reads_window<E: Exec + 'static + Send + Sync>(
    exec: &Arc<E>,
    picker: crate::picker::Picker,
) -> Harness<'static, App> {
    window_on("full", exec, picker, &[])
}

/// Opens the More tab, as a person does.
fn more(h: &mut Harness<'static, App>) {
    h.get_by_role_and_label(egui::Role::Tab, TAB_MORE).click();
    h.run_steps(8);
}

/// The calls that change something: the reads of free space and the update check are left out.
fn writes(exec: &Recording) -> Vec<Vec<String>> {
    exec.calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| !matches!(c.first().map(String::as_str), Some("space" | "update")))
        .cloned()
        .collect()
}

/// What the window shows under a label: the first of the nodes that carry it (the title of a group or a dialog is
/// drawn as a heading and as a label too).
trait Shown {
    fn first_label<'a>(&'a self, label: &'a str) -> Option<egui_kittest::Node<'a>>;
    fn first_label_contains<'a>(&'a self, part: &'a str) -> Option<egui_kittest::Node<'a>>;
    fn pick<'a>(&'a self, label: &'a str) -> egui_kittest::Node<'a>;
}

impl Shown for Harness<'static, App> {
    fn first_label<'a>(&'a self, label: &'a str) -> Option<egui_kittest::Node<'a>> {
        self.query_all_by_label(label).next()
    }
    fn first_label_contains<'a>(&'a self, part: &'a str) -> Option<egui_kittest::Node<'a>> {
        self.query_all_by_label_contains(part).next()
    }
    fn pick<'a>(&'a self, label: &'a str) -> egui_kittest::Node<'a> {
        self.first_label(label)
            .unwrap_or_else(|| panic!("{label} is drawn"))
    }
}

/// The download cache of the fixture's instance, as the platform writes the path.
fn cache_path() -> String {
    std::path::Path::new("/users/player/raul-storage/instance")
        .join("downloads")
        .display()
        .to_string()
}

fn called(exec: &Reads, words: &[&str]) -> bool {
    exec.calls.lock().unwrap().iter().any(|c| {
        c.iter()
            .map(String::as_str)
            .take(words.len())
            .eq(words.iter().copied())
    })
}

/// Steps the window until `done` holds (a job answers from a thread of its own), for up to about ten seconds,
/// since a slow CI runner can take a few seconds to answer.
#[track_caller]
fn until(h: &mut Harness<'static, App>, done: impl Fn(&Harness<'static, App>) -> bool) {
    for _ in 0..1000 {
        h.run_steps(2);
        if done(h) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let labels: Vec<String> = h
        .root()
        .query_all(egui_kittest::kittest::By::new())
        .filter_map(|n| {
            n.accesskit_node()
                .label()
                .or_else(|| n.accesskit_node().value())
        })
        .collect();
    panic!("the window never showed the answer; it shows {labels:?}");
}

/// The address the next frame asks the system to open.
fn opened(h: &mut Harness<'static, App>) -> Option<String> {
    h.step();
    h.output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        })
}

#[test]
fn the_general_tab_lists_the_games_and_the_storage_with_browse_and_find() {
    let h = window("full");
    assert_eq!(h.query_all_by_label(BROWSE).count(), 3);
    assert_eq!(h.query_all_by_label(FIND).count(), 2);
    for (name, note) in [
        (FOLDER_FNV, NOTE_REQUIRED),
        (FOLDER_FO3, NOTE_FALLOUT3),
        (LABEL_STORAGE, NOTE_STORAGE),
    ] {
        assert!(
            h.query_by_role_and_label(egui::Role::TextInput, &named_field(name, note))
                .is_some(),
            "{name} has its field"
        );
    }
    assert!(h.first_label(INSTALL_TTW).is_some());
    assert!(h.first_label(SECTION_GAMES).is_some());
    assert!(h.first_label(SECTION_STORAGE).is_some());
    assert!(h.first_label(SECTION_NEXUS).is_some());
}

#[test]
fn browse_opens_the_dialog_and_saves_the_folder_it_gives_and_cancel_changes_nothing() {
    use crate::picker::{Picker, Reply, fake::Answers};
    for (reply, saved) in [
        (Reply::Chosen("/picked/new-vegas".into()), true),
        (Reply::Cancelled, false),
    ] {
        let exec = Arc::new(Recording::default());
        let mut h = window_on(
            "full",
            &exec,
            Picker::with(Arc::new(Answers::new(reply))),
            &["config-set"],
        );
        h.get_all_by_label(BROWSE).next().unwrap().click();
        let set_now = || {
            exec.calls.lock().unwrap().iter().any(|c| {
                c.starts_with(&["config".to_owned(), "set".into(), "game.newvegas".into()])
                    && c[3] == "/picked/new-vegas"
            })
        };
        // A save is waited for (up to ten seconds on a slow runner); a cancel gets the same frames to show that
        // nothing is saved.
        let start = std::time::Instant::now();
        for i in 0.. {
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
            if (saved && set_now()) || (!saved && i >= 50) || start.elapsed().as_secs() >= 10 {
                break;
            }
        }
        let calls = exec.calls.lock().unwrap().clone();
        assert_eq!(set_now(), saved, "{calls:?}");
    }
}

#[test]
fn a_browse_without_a_dialog_says_so() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Recording::default());
    let none = Picker::with(Arc::new(Answers::new(Reply::Unavailable)));
    let mut h = window_on("full", &exec, none, &["config-set"]);
    h.get_all_by_label(BROWSE).next().unwrap().click();
    until(&mut h, |h| {
        h.first_label_contains(folders::NO_DIALOG).is_some()
    });
    assert!(
        h.first_label_contains(folders::NO_DIALOG).is_some(),
        "the page says that no dialog can open"
    );
    assert_eq!(writes(&exec), Vec::<Vec<String>>::new());
}

#[test]
fn a_dialog_that_cannot_open_says_so_in_settings() {
    use crate::picker::{Picker, fake::Answers};
    let exec = Arc::new(Recording::default());
    let mut h = window_on(
        "full",
        &exec,
        Picker::with(Arc::new(Answers::failing_at_the_click())),
        &["config-set"],
    );
    h.get_all_by_label(BROWSE).next().unwrap().click();
    // The answer comes from a thread of its own and is taken on a later frame: wait for what it says on screen.
    until(&mut h, |h| {
        h.first_label_contains(folders::NO_DIALOG).is_some()
    });
    assert_eq!(writes(&exec), Vec::<Vec<String>>::new());
}

#[test]
fn a_dialog_answered_after_the_page_was_left_neither_blocks_other_pages_nor_applies_later() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Recording::default());
    let backend = Arc::new(Answers::held(Reply::Chosen("/late/folder".into())));
    let mut h = window_on(
        "full",
        &exec,
        Picker::with(backend.clone()),
        &["config-set"],
    );
    h.get_all_by_label(BROWSE).next().unwrap().click();
    h.run_steps(4);
    h.state_mut().open(View::Page(PageId::Versions));
    h.run_steps(4);
    assert!(
        h.state_mut().shell_mut().picker.is_open(),
        "a dialog that is really open still blocks a second one"
    );
    backend.release();
    crate::picker::fake::until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    h.run_steps(4);
    assert!(
        !h.state_mut().shell_mut().picker.is_open(),
        "the answer nobody collected does not block the other pages"
    );
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(8);
    assert!(
        writes(&exec).is_empty(),
        "the old answer is not applied when the page comes back"
    );
}

#[test]
fn leaving_a_changed_field_saves_it_through_raul_config_set() {
    covers(&[ids::gui::pages::SETTINGS_SAVE]);
    let exec = Arc::new(Recording::default());
    let mut h = window_on(
        "partial",
        &exec,
        crate::picker::Picker::default(),
        &["config-list", "config-get", "config-set", "config-unset"],
    );
    let label = named_field(FOLDER_FO3, NOTE_FALLOUT3);
    h.get_by_role_and_label(egui::Role::TextInput, &label)
        .click();
    h.run_steps(8);
    h.get_by_role_and_label(egui::Role::TextInput, &label)
        .type_text("/g/fo3");
    h.run_steps(8);
    h.key_press(egui::Key::Enter);
    until(&mut h, |_| !writes(&exec).is_empty());
    assert_eq!(
        writes(&exec).first().cloned(),
        Some(
            ["config", "set", "game.fallout3", "/g/fo3", "--json"]
                .map(String::from)
                .to_vec()
        )
    );
    until(&mut h, |h| h.first_label(folders::SAVED_FALLOUT3).is_some());
}

#[test]
fn a_refused_path_says_why_and_a_configuration_that_cannot_be_read_can_be_tried_again() {
    let h = window("refused");
    assert!(
        h.query_all_by_label_contains("no FalloutNV.exe in it")
            .next()
            .is_some(),
        "the reason of the refusal stands under the field"
    );
    let h = window("loading");
    assert!(h.first_label(folders::FOLDERS_READING).is_some());
    let exec = Arc::new(Reads::default());
    let mut h = window_on(
        "error",
        &exec,
        crate::picker::Picker::default(),
        &["config-list"],
    );
    assert!(h.first_label(folders::FOLDERS_UNREAD.what).is_some());
    h.pick(folders::FOLDERS_RETRY).click();
    until(&mut h, |_| called(&exec, &["config", "list"]));
}

#[test]
fn once_ttw_is_a_mod_the_games_list_shows_it_installed_and_links_to_the_mod_list() {
    let mut h = window("ttw-added");
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, LABEL_TTW_MOD)
            .is_some()
    );
    assert!(h.first_label(SHOW_IN_MODS).is_some());
    assert!(h.first_label(INSTALL_TTW).is_none());
    h.pick(SHOW_IN_MODS).click();
    h.run_steps(4);
    assert_eq!(h.state_mut().view(), View::Page(PageId::Mods));
}

#[test]
fn the_install_row_starts_the_tale_of_two_wastelands_flow_when_it_is_not_installed() {
    let exec = Arc::new(Reads::default());
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    h.pick(INSTALL_TTW).click();
    h.run_steps(4);
    assert_eq!(h.state_mut().view(), View::Flow(Flow::Ttw));
}

#[test]
fn a_mod_list_that_cannot_be_read_is_not_a_not_installed_row() {
    // The mod list read runs through the command line, so the test scripts it and answers it with a document that is
    // not a mod list.
    let exec = Arc::new(Reads {
        mods_ok: false,
        ..Reads::default()
    });
    let mut jobs = Jobs::new(exec).scripted(&["mods-list"]);
    let mut page = Settings::with(State::loaded(partial_config()));
    let mut shell = crate::pages::ShellState::default();
    let mut dialogs = crate::dialog::Dialogs::default();
    let tokens = crate::theme::DARK;
    {
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.read_ttw(&mut cx);
    }
    jobs.wait_all(std::time::Duration::from_millis(500));
    {
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.take_answers(&mut cx);
    }
    assert!(page.ttw_installed.is_none(), "the list was not read");
    let app = App::fixture(Fixture::new("ttw-unknown", page), jobs);
    let mut h = Harness::builder()
        .with_size([1280.0, 1800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(8);
    assert!(h.first_label(TTW_READ_AGAIN).is_some());
    assert!(
        h.first_label(INSTALL_TTW).is_none(),
        "no install is offered for an unknown state"
    );
}

#[test]
fn reading_the_mod_list_again_asks_for_it_once_more() {
    let exec = Arc::new(Reads {
        mods_ok: true,
        ..Reads::default()
    });
    let mut jobs = Jobs::new(exec.clone()).scripted(&["mods-list"]);
    let mut page = Settings::with(State::loaded(partial_config()));
    page.ttw_failed = true;
    let mut shell = crate::pages::ShellState::default();
    let mut dialogs = crate::dialog::Dialogs::default();
    let tokens = crate::theme::DARK;
    let mut cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut dialogs,
        jobs: &mut jobs,
        repaint: None,
    };
    let ctx = egui::Context::default();
    assert_eq!(page.ttw_row().extra, view::Extra::ReadTtw);
    page.apply(&ctx, &mut cx, vec![Act::ReadTtw]);
    assert_eq!(page.ttw_row().extra, view::Extra::None, "it reads now");
    assert_eq!(page.ttw_row().folder.why.as_deref(), Some(TTW_READING));
    cx.jobs.wait_all(std::time::Duration::from_secs(5));
    page.take_answers(&mut cx);
    assert_eq!(page.ttw_installed, Some(false));
    assert_eq!(page.ttw_row().extra, view::Extra::InstallTtw);
    assert_eq!(
        page.ttw_row().folder.why.as_deref(),
        Some(TTW_NOT_INSTALLED)
    );
    assert!(called(&exec, &["mods"]));
}

#[test]
fn the_storage_row_shows_the_free_space_raul_space_reads() {
    let exec = Arc::new(Reads::default());
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    until(&mut h, |h| h.first_label_contains("11 GB free").is_some());
    assert!(called(
        &exec,
        &["space", "--folder", "/users/player/raul-storage"]
    ));
}

#[test]
fn a_failed_free_space_read_is_not_a_found_mark_and_can_be_asked_again() {
    let exec = Arc::new(Reads {
        fail_space: true,
        ..Reads::default()
    });
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    until(&mut h, |h| {
        h.first_label_contains(folders::SPACE_UNKNOWN).is_some()
    });
    assert!(
        h.first_label_contains("GB free").is_none(),
        "a failed read is not a green Found"
    );
    let spaces = |exec: &Arc<Reads>| {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.first().map(String::as_str) == Some("space"))
            .count()
    };
    let before = spaces(&exec);
    h.pick(folders::READ_AGAIN).click();
    until(&mut h, |_| spaces(&exec) > before);
}

#[test]
fn find_shows_that_it_is_looking_and_cannot_be_pressed_while_it_runs() {
    let reads = Arc::new(Reads::default());
    let exec = Arc::new(SlowFind(reads));
    let mut h = window_on("full", &exec, crate::picker::Picker::default(), &["detect"]);
    h.get_all_by_label(FIND).next().unwrap().click();
    h.run_steps(2);
    assert!(
        h.first_label_contains(folders::FOLDER_LOOKING).is_some(),
        "the row says it is looking"
    );
    assert!(
        h.get_all_by_label(FIND)
            .next()
            .unwrap()
            .accesskit_node()
            .is_disabled(),
        "Find waits for the answer"
    );
    until(&mut h, |h| {
        h.first_label_contains("no game found").is_some()
    });
}

#[test]
fn the_download_cache_row_names_the_folder_and_opens_it() {
    let mut h = window("full");
    let label = named_field(LABEL_DOWNLOAD_CACHE, NOTE_DOWNLOAD_CACHE);
    let field = h.get_by_role_and_label(egui::Role::TextInput, &label);
    assert_eq!(
        field.accesskit_node().value().as_deref(),
        Some(cache_path().as_str()),
        "the row says where the archives are"
    );
    assert!(h.first_label_contains("Clean up").is_none());
    h.get_all_by_label(OPEN).nth(4).unwrap().click();
    let url = opened(&mut h).expect("the folder was handed to the system");
    assert!(
        url.starts_with("file:///") && url.ends_with("downloads"),
        "{url}"
    );
}

#[test]
fn the_groups_fold_and_keep_their_fold() {
    let mut h = window("full");
    assert!(h.first_label(INSTALL_TTW).is_some());
    h.pick(SECTION_GAMES).click();
    h.run_steps(4);
    assert!(h.first_label(INSTALL_TTW).is_none(), "the group folded");
    assert_eq!(
        group_fold(&h.ctx, FOLD_SCOPE, Group::Games.key()),
        Some(false)
    );
    h.pick(SECTION_GAMES).click();
    h.run_steps(4);
    assert!(h.first_label(INSTALL_TTW).is_some(), "the group opened");
}

#[test]
fn the_appearance_switches_change_the_display_live() {
    let mut h = window("full");
    more(&mut h);
    assert_eq!(theme::display(&h.ctx), theme::Display::default());
    h.get_by_role_and_label(egui::Role::Switch, LABEL_HIGH_CONTRAST)
        .click();
    h.run_steps(4);
    h.get_by_role_and_label(egui::Role::Switch, LABEL_LARGER_TEXT)
        .click();
    h.run_steps(4);
    h.get_by_role_and_label(egui::Role::Switch, LABEL_REDUCE_MOTION)
        .click();
    h.run_steps(4);
    let now = theme::display(&h.ctx);
    assert!(now.high_contrast && now.larger_text && now.reduce_motion);
}

#[test]
fn the_update_check_switch_reads_raul_update_auto_and_writes_the_change() {
    let exec = Arc::new(Reads::default());
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    more(&mut h);
    until(&mut h, |_| called(&exec, &["update", "auto"]));
    until(&mut h, |h| {
        h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK_SWITCH)
            .accesskit_node()
            .toggled()
            == Some(egui::accesskit::Toggled::True)
    });
    h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK_SWITCH)
        .click();
    until(&mut h, |_| called(&exec, &["update", "auto", "off"]));
}

#[test]
fn the_engine_channel_cannot_be_clicked_until_the_toolbox_can_set_it() {
    let exec = Arc::new(Reads::default());
    let h = window_on(
        "engine-channel",
        &exec,
        crate::picker::Picker::default(),
        &[],
    );
    assert!(h.first_label(LABEL_ENGINE_CHANNEL).is_some());
    assert!(
        h.pick(CHANNEL_ROLLING).accesskit_node().is_disabled(),
        "the channel control is disabled"
    );
    assert!(
        h.first_label_contains(CHANNEL_READ_ONLY).is_some(),
        "the row says why"
    );
    // Without a source that reads it the control is there, and the row says nothing of a reason.
    let h = window("high-contrast");
    assert!(h.first_label(CHANNEL_ROLLING).is_some());
    assert!(h.first_label_contains(CHANNEL_READ_ONLY).is_none());
}

#[test]
fn a_failed_update_check_setting_is_said_and_can_be_read_again() {
    /// Records every call, so the retry can be counted (the setting can be read again).
    struct Broken {
        calls: Mutex<Vec<Vec<String>>>,
    }
    impl Exec for Broken {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if args.first().map(String::as_str) == Some("update") {
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "the setting file is read only".to_owned(),
                });
            }
            Reads::default().run(args)
        }
    }
    let exec = Arc::new(Broken {
        calls: Mutex::new(Vec::new()),
    });
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    more(&mut h);
    until(&mut h, |h| h.first_label(AUTO_CHECK_UNREAD.what).is_some());
    assert!(
        h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK_SWITCH)
            .accesskit_node()
            .is_disabled(),
        "the switch is off with the reason shown"
    );
    let reads = |exec: &Arc<Broken>| {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.first().map(String::as_str) == Some("update"))
            .count()
    };
    let before = reads(&exec);
    h.pick(RETRY).click();
    until(&mut h, |_| reads(&exec) > before);
}

#[test]
fn an_update_check_answer_nobody_understands_is_said_in_words_under_both_rows() {
    /// The update command goes through but answers something else than the setting.
    struct Odd;
    impl Exec for Odd {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.first().map(String::as_str) == Some("update") {
                return Ok(Output {
                    code: Some(0),
                    stdout: "{}".to_owned(),
                    stderr: String::new(),
                });
            }
            Reads::default().run(args)
        }
    }
    let mut h = reads_window(&Arc::new(Odd), crate::picker::Picker::default());
    more(&mut h);
    until(&mut h, |h| h.first_label(AUTO_CHECK_UNREAD.what).is_some());
    let said = h
        .pick(AUTO_CHECK_UNREAD.what)
        .accesskit_node()
        .description()
        .unwrap_or_default();
    assert!(said.contains(AUTO_CHECK_NOT_UNDERSTOOD), "{said}");
    assert!(!said.contains("exited with code"), "{said}");
    let top = |label: &str| {
        h.pick(label)
            .accesskit_node()
            .raw_bounds()
            .expect("the label has bounds")
            .y0
    };
    assert!(
        top(AUTO_CHECK_UNREAD.what) > top(LABEL_ENGINE_CHANNEL),
        "the error does not part the rows of the group"
    );
}

#[test]
fn a_failed_write_of_the_update_check_says_so_instead_of_flipping_back_silently() {
    /// Records every call. The read of the setting goes through; only the write is refused.
    struct BrokenWrite {
        calls: Mutex<Vec<Vec<String>>>,
    }
    impl Exec for BrokenWrite {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if args.first().map(String::as_str) == Some("update") {
                if args.len() > 2 {
                    return Ok(Output {
                        code: Some(1),
                        stdout: String::new(),
                        stderr: "the setting file is read only".to_owned(),
                    });
                }
                return Ok(Output {
                    code: Some(0),
                    stdout: "update check at start: on\n".to_owned(),
                    stderr: String::new(),
                });
            }
            Reads::default().run(args)
        }
    }
    let exec = Arc::new(BrokenWrite {
        calls: Mutex::new(Vec::new()),
    });
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    more(&mut h);
    until(&mut h, |h| {
        !h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK_SWITCH)
            .accesskit_node()
            .is_disabled()
    });
    h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK_SWITCH)
        .click();
    until(&mut h, |h| {
        h.first_label(AUTO_CHECK_NOT_SAVED.what).is_some()
    });
}

#[test]
fn the_start_again_row_asks_first_and_leads_to_the_setup_flow() {
    let exec = Arc::new(Reads::default());
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    more(&mut h);
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, RUN_SETUP)
        .last()
        .unwrap()
        .click();
    h.run_steps(4);
    assert!(
        h.first_label(RUN_SETUP_TITLE).is_some(),
        "the confirmation opens first"
    );
    assert_ne!(h.state_mut().view(), View::Flow(Flow::Setup));
    // Cancel leaves everything as it was.
    h.pick(crate::pages::parts::confirm::CANCEL).click();
    h.run_steps(4);
    assert!(h.first_label(RUN_SETUP_TITLE).is_none());
    assert_ne!(h.state_mut().view(), View::Flow(Flow::Setup));
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, RUN_SETUP)
        .last()
        .unwrap()
        .click();
    h.run_steps(4);
    h.pick(RUN_SETUP_ACTION).click();
    h.run_steps(4);
    assert_eq!(h.state_mut().view(), View::Flow(Flow::Setup));
}

#[test]
fn the_first_read_of_the_settings_does_not_hold_the_window() {
    struct Slow;
    impl Exec for Slow {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            std::thread::sleep(std::time::Duration::from_millis(100));
            Err("late".to_owned())
        }
    }
    let mut jobs = Jobs::new(Arc::new(Slow)).scripted(&["config-list"]);
    let mut page = Settings::default();
    let mut shell = crate::pages::ShellState::default();
    let mut dialogs = crate::dialog::Dialogs::default();
    let tokens = crate::theme::DARK;
    page.load(&mut PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut dialogs,
        jobs: &mut jobs,
        repaint: None,
    });
    assert!(
        !jobs.wait_all(std::time::Duration::ZERO),
        "the load returned before the read ended"
    );
    assert_eq!(page.bar_view().status.1, STATE_READING);
    assert!(jobs.wait_all(std::time::Duration::from_secs(10)));
}

#[test]
fn the_waiting_notice_of_the_first_read_spins_at_once() {
    /// Answers only once the test releases it, or after ten seconds.
    struct Unanswered(Arc<std::sync::atomic::AtomicBool>);
    impl Exec for Unanswered {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            for _ in 0..2000 {
                if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err("late".to_owned())
        }
    }
    let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let jobs = Jobs::new(Arc::new(Unanswered(Arc::clone(&release)))).scripted(&["config-list"]);
    let mut app = App::new(jobs);
    app.open(View::Page(PageId::Settings));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    assert!(h.query_all_by_label(STATE_READING).count() > 0);
    assert!(h.first_label(folders::FOLDERS_READING).is_some());
    assert_eq!(
        h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay,
        std::time::Duration::ZERO,
        "the spinner turns"
    );
    release.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10))
    );
}

/// Opens the bug report from the Advanced group.
fn open_bug_report(h: &mut Harness<'static, App>) {
    more(h);
    h.get_all_by_label(BUG_REPORT_BUTTON)
        .next()
        .unwrap()
        .click();
    h.run_steps(8);
}

#[test]
fn the_bug_report_saves_the_zip_the_person_picks_through_raul_report_bug() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
        "/out/raul-bug-report.zip".into(),
    ))));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    assert!(h.first_label(crate::pages::bug_report::TITLE).is_some());
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    until(&mut h, |h| {
        h.first_label(crate::pages::bug_report::SAVED_TITLE)
            .is_some()
    });
    assert!(called(
        &exec,
        &["report", "bug", "-o", "/out/raul-bug-report.zip"]
    ));
    assert!(!called(
        &exec,
        &[
            "report",
            "bug",
            "-o",
            "/out/raul-bug-report.zip",
            "--hide-names"
        ]
    ));
}

#[test]
fn the_bug_report_hides_mod_and_plugin_names_when_the_switch_is_on() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.get_by_role_and_label(egui::Role::Switch, crate::pages::bug_report::HIDE)
        .click();
    h.run_steps(4);
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    until(&mut h, |_| {
        called(
            &exec,
            &["report", "bug", "-o", "/out/r.zip", "--hide-names"],
        )
    });
}

#[test]
fn cancelling_the_save_dialog_keeps_the_bug_report_choices() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let picker = Picker::with(Arc::new(Answers::new(Reply::Cancelled)));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    h.run_steps(8);
    assert!(h.first_label(crate::pages::bug_report::TITLE).is_some());
    assert!(!called(&exec, &["report"]));
}

#[test]
fn a_bug_report_that_cannot_be_written_says_why() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads {
        fail_report: true,
        ..Reads::default()
    });
    let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    until(&mut h, |h| {
        h.first_label_contains("the folder is read only").is_some()
    });
}

#[test]
fn a_save_dialog_that_cannot_open_says_so_in_the_bug_report() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let picker = Picker::with(Arc::new(Answers::new(Reply::Unavailable)));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    until(&mut h, |h| {
        h.first_label_contains(crate::pages::bug_report::NO_DIALOG_HERE)
            .is_some()
    });
}

/// While the save dialog is open the form takes nothing, so no second dialog is asked for.
#[test]
fn the_bug_report_form_is_read_only_while_the_save_dialog_is_open() {
    use crate::pages::bug_report::{CANCEL, HIDE, SAVE_ZIP, SAVED_TITLE};
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let backend = Arc::new(Answers::held(Reply::Chosen("/out/r.zip".into())));
    let mut h = reads_window(&exec, Picker::with(backend.clone()));
    open_bug_report(&mut h);
    h.pick(SAVE_ZIP).click();
    until(&mut h, |h| h.pick(SAVE_ZIP).accesskit_node().is_disabled());
    assert!(h.pick(CANCEL).accesskit_node().is_disabled());
    assert!(
        h.get_by_role_and_label(egui::accesskit::Role::Switch, HIDE)
            .accesskit_node()
            .is_disabled(),
        "the choices cannot change under the answer"
    );
    h.pick(SAVE_ZIP).click();
    h.run_steps(4);
    backend.release();
    until(&mut h, |h| h.first_label(SAVED_TITLE).is_some());
    assert_eq!(backend.asked.lock().unwrap().len(), 1, "asked once");
}

/// "Show in folder" hands the system the folder of the zip, its spaces encoded.
#[test]
fn show_in_folder_opens_the_folder_of_the_zip() {
    use crate::pages::bug_report::{SAVE_ZIP, SAVED_TITLE, SHOW_FOLDER};
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Reads::default());
    let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
        "/out/my reports/r.zip".into(),
    ))));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.pick(SAVE_ZIP).click();
    until(&mut h, |h| h.first_label(SAVED_TITLE).is_some());
    h.run_steps(4);
    h.pick(SHOW_FOLDER).click();
    assert_eq!(opened(&mut h), Some("file:///out/my%20reports".to_owned()));
}

#[test]
fn closing_the_bug_report_hides_it_without_saving() {
    let exec = Arc::new(Reads::default());
    let mut h = reads_window(&exec, crate::picker::Picker::default());
    open_bug_report(&mut h);
    h.pick(crate::pages::bug_report::CANCEL).click();
    h.run_steps(8);
    assert!(h.first_label(crate::pages::bug_report::TITLE).is_none());
    assert!(!called(&exec, &["report"]));
}

/// The Making dialog shows that it works and can be left: Cancel closes it while the report runs.
#[test]
fn the_making_bug_report_says_it_works_and_can_be_left() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let reads = Arc::new(Reads::default());
    let exec = Arc::new(SlowReport(reads.clone()));
    let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
    let mut h = reads_window(&exec, picker);
    open_bug_report(&mut h);
    h.pick(crate::pages::bug_report::SAVE_ZIP).click();
    until(&mut h, |h| {
        h.first_label(crate::pages::bug_report::BUSY_TITLE)
            .is_some()
    });
    h.pick(crate::pages::bug_report::CANCEL).click();
    // The report goes on for its 400 ms; while it does, the dialog stays closed and the Saved view, which the job's
    // answer would bring, is never shown.
    let mut seen = Vec::new();
    for _ in 0..100 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
        if h.first_label(crate::pages::bug_report::TITLE).is_some()
            || h.first_label(crate::pages::bug_report::SAVED_TITLE)
                .is_some()
        {
            seen.push(true);
        }
    }
    assert!(
        seen.is_empty(),
        "the closed dialog came back while the report ran"
    );
    assert!(called(&reads, &["report"]), "the report itself went on");
}

#[test]
fn the_bug_report_fixture_opens_the_dialog() {
    let h = window("bug-report");
    assert!(h.first_label(crate::pages::bug_report::TITLE).is_some());
}

// ---------------------------------------------------------------------------------------------------------------
// The Nexus key

/// The window on Settings with a keyring of its own, a configuration folder of its own and a fake Nexus.
fn check_window(
    keyring: Arc<Memory>,
    name: &str,
    transport: Arc<dyn raul_core::nexus::Transport + Send + Sync>,
) -> (Harness<'static, App>, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("raul-gui-nexus-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let deps = raul_ui_service::nexus::NexusDeps {
        keyring,
        transport,
        env: None,
    };
    let jobs = Jobs::new(Arc::new(Recording::default()))
        .scripted(&["config-list", "config-get", "config-set", "config-unset"])
        .with_context(raul_core::context::Context::new().with_config_folder(&dir))
        .with_nexus(deps);
    // The key status is not given: the page reads it as it does on its first visit.
    let fixture = Fixture::new(
        "nexus-live",
        Settings::with_nexus(State::loaded(partial_config()), nexus::State::default()),
    );
    let app = App::fixture(fixture, jobs);
    let mut h = Harness::builder()
        .with_size([1280.0, 1400.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(8);
    (h, dir)
}

/// Whether the field for the key is shown.
fn key_field_shown(h: &Harness<'static, App>) -> bool {
    h.query_by_role_and_label(egui::Role::PasswordInput, KEY_FIELD)
        .is_some()
}

/// Types `TYPED` into the key field, as a person does.
fn type_key(h: &mut Harness<'static, App>) {
    h.get_by_role_and_label(egui::Role::PasswordInput, KEY_FIELD)
        .click();
    h.run_steps(4);
    h.get_by_role_and_label(egui::Role::PasswordInput, KEY_FIELD)
        .type_text(TYPED);
    h.run_steps(4);
}

/// Opens the menu of the account row.
fn open_menu(h: &mut Harness<'static, App>) {
    h.pick(MENU_TITLE).click();
    h.run_steps(4);
}

#[test]
fn the_key_is_saved_checked_and_cleared_without_ever_being_shown() {
    let keyring = Arc::new(Memory::default());
    let gate = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (mut h, dir) = check_window(keyring.clone(), "flow", Arc::new(Held(gate.clone())));
    // The status is read when the page first shows: no key, so the field is there.
    until(&mut h, key_field_shown);
    assert!(
        h.get_by_role_and_label(egui::Role::Button, KEY_SAVE)
            .accesskit_node()
            .is_disabled(),
        "nothing typed, nothing to save"
    );
    type_key(&mut h);
    // Nothing the window exposes holds the typed key, not even the field.
    let leaks = |h: &Harness<'static, App>| {
        h.root()
            .query_all(egui_kittest::kittest::By::new())
            .any(|n| {
                let a = n.accesskit_node();
                [a.label(), a.value()]
                    .into_iter()
                    .flatten()
                    .any(|t| t.contains(TYPED))
            })
    };
    assert!(!leaks(&h), "the typed key is on screen");
    h.get_by_role_and_label(egui::Role::Button, KEY_SAVE)
        .click();
    // The check that follows the save is held at Nexus, so the footer still says the key was saved.
    until(&mut h, |h| h.first_label(NEXUS_SAVED).is_some());
    assert_eq!(keyring.value.lock().unwrap().as_deref(), Some(TYPED));
    // The save checks the key by itself (the demo does): the account shows without a second click.
    gate.store(true, std::sync::atomic::Ordering::SeqCst);
    until(&mut h, |h| h.first_label("Courier6").is_some());
    assert!(h.query_all_by_label(PREMIUM).count() > 0, "premium");
    let settings = std::fs::read_to_string(dir.join("settings.toml")).unwrap();
    assert!(settings.contains("Courier6") && !settings.contains(TYPED));
    assert!(!leaks(&h));

    open_menu(&mut h);
    assert!(
        h.first_label_contains(nexus_row::KEPT_IN).is_some(),
        "the menu says where the key is kept"
    );
    h.pick(CHECK_NOW).click();
    until(&mut h, |h| h.first_label(NEXUS_CHECKED_PREMIUM).is_some());
    let settings = std::fs::read_to_string(dir.join("settings.toml")).unwrap();
    assert!(settings.contains("Courier6") && !settings.contains(TYPED));
    assert!(!leaks(&h));

    open_menu(&mut h);
    h.pick(nexus_row::REMOVE_KEY).click();
    until(&mut h, |h| h.first_label(NEXUS_REMOVE_TITLE).is_some());
    h.pick(NEXUS_REMOVE_ACTION).click();
    until(&mut h, key_field_shown);
    assert_eq!(*keyring.value.lock().unwrap(), None);
    assert!(
        h.first_label("Courier6").is_none(),
        "the account is forgotten with the key"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn removing_the_key_can_be_cancelled_and_a_key_can_be_replaced() {
    let keyring = Arc::new(Memory::default());
    *keyring.value.lock().unwrap() = Some(TYPED.to_owned());
    let (mut h, dir) = check_window(keyring.clone(), "replace", Arc::new(Premium));
    until(&mut h, |h| {
        h.first_label("Courier6").is_none() && !key_field_shown(h)
    });
    until(&mut h, |h| h.first_label(MENU_TITLE).is_some());
    open_menu(&mut h);
    h.pick(nexus_row::REMOVE_KEY).click();
    until(&mut h, |h| h.first_label(NEXUS_REMOVE_TITLE).is_some());
    h.pick(crate::pages::parts::confirm::CANCEL).click();
    h.run_steps(4);
    assert!(h.first_label(NEXUS_REMOVE_TITLE).is_none());
    assert_eq!(
        keyring.value.lock().unwrap().as_deref(),
        Some(TYPED),
        "kept"
    );
    // Replace shows the field, with Cancel to bring the account back.
    open_menu(&mut h);
    h.pick(nexus_row::REPLACE_KEY).click();
    h.run_steps(4);
    assert!(key_field_shown(&h));
    h.pick(nexus_row::CANCEL).click();
    h.run_steps(4);
    assert!(!key_field_shown(&h));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn without_a_keyring_save_keeps_the_key_in_a_file_and_the_page_says_so() {
    let keyring = Arc::new(Memory {
        broken: true,
        ..Memory::default()
    });
    let (mut h, dir) = check_window(keyring, "file", Arc::new(Premium));
    until(&mut h, key_field_shown);
    assert!(
        h.first_label_contains(nexus_row::NO_KEYRING).is_some(),
        "the page says there is no keyring"
    );
    type_key(&mut h);
    h.get_by_role_and_label(egui::Role::Button, SAVE_FILE)
        .click();
    until(&mut h, |h| h.first_label(MENU_TITLE).is_some());
    open_menu(&mut h);
    assert!(h.first_label_contains(nexus_row::KEPT_IN).is_some());
    let file = dir.join("nexus-api-key");
    assert_eq!(std::fs::read_to_string(file).unwrap().trim(), TYPED);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_key_saves_by_itself_once_it_is_typed_and_left_alone() {
    let keyring = Arc::new(Memory::default());
    let (mut h, dir) = check_window(keyring.clone(), "as-typed", Arc::new(Premium));
    until(&mut h, key_field_shown);
    type_key(&mut h);
    // No Save, no Enter: the key is stored once the typing stopped.
    until(&mut h, |_| keyring.value.lock().unwrap().is_some());
    assert_eq!(keyring.value.lock().unwrap().as_deref(), Some(TYPED));
    until(&mut h, |h| h.first_label("Courier6").is_some());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn enter_saves_the_key_too() {
    let keyring = Arc::new(Memory::default());
    let (mut h, dir) = check_window(keyring.clone(), "enter", Arc::new(Premium));
    until(&mut h, key_field_shown);
    type_key(&mut h);
    h.key_press(egui::Key::Enter);
    until(&mut h, |_| keyring.value.lock().unwrap().is_some());
    assert_eq!(keyring.value.lock().unwrap().as_deref(), Some(TYPED));
    let _ = std::fs::remove_dir_all(dir);
}

/// A Nexus whose key is refused, or that cannot be reached, is not a success: the footer and the account row say so.
#[test]
fn a_refused_or_unreachable_check_is_not_a_success() {
    for (transport, toast, why) in [
        (
            Arc::new(Refused) as Arc<dyn raul_core::nexus::Transport + Send + Sync>,
            NEXUS_REFUSED_TOAST,
            WHAT_REFUSED,
        ),
        (
            Arc::new(Down) as Arc<dyn raul_core::nexus::Transport + Send + Sync>,
            NEXUS_OFFLINE_TOAST,
            WHAT_OFFLINE,
        ),
    ] {
        let keyring = Arc::new(Memory::default());
        let (mut h, dir) = check_window(keyring, "check-fails", transport);
        until(&mut h, key_field_shown);
        type_key(&mut h);
        // The save checks the key by itself; this check does not succeed.
        h.get_by_role_and_label(egui::Role::Button, KEY_SAVE)
            .click();
        until(&mut h, |h| h.first_label(toast).is_some());
        assert!(
            h.query_all_by_label_contains(why).count() > 0,
            "the account row says why the account is not known"
        );
        assert!(
            h.query_all_by_label(nexus_row::NOT_CHECKED).count() > 0,
            "the account is not checked"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn the_nexus_fixtures_show_each_state_of_the_row() {
    let h = window("nexus-premium");
    assert!(h.first_label("Courier6").is_some());
    assert!(h.first_label(PREMIUM).is_some());
    let h = window("nexus-free");
    assert!(h.first_label(nexus_row::FREE).is_some());
    let h = window("nexus-unchecked");
    assert!(h.first_label(nexus_row::KEY_SAVED).is_some());
    let h = window("nexus-checking");
    assert!(h.first_label(nexus_row::CHECKING).is_some());
    let h = window("nexus-no-keyring");
    assert!(key_field_shown(&h));
    assert!(h.first_label_contains(nexus_row::NO_KEYRING).is_some());
    let h = window("nexus-refused");
    assert!(
        h.first_label_contains("Nexus does not accept this API key")
            .is_some()
    );
    let h = window("nexus-environment");
    assert!(h.first_label(MENU_TITLE).is_some());
    let h = window("nexus-unreadable");
    assert!(key_field_shown(&h));
}

#[test]
fn a_key_status_that_cannot_be_read_can_be_read_again() {
    let mut fixture = Fixture::new(
        "nexus-unread",
        Settings::with_nexus(
            State::loaded(partial_config()),
            nexus::State {
                status: Fetch::Failed("the keyring did not answer".to_owned()),
                ..nexus::State::default()
            },
        ),
    );
    fixture.shell.picker = crate::picker::Picker::default();
    let keyring = Arc::new(Memory::default());
    let deps = raul_ui_service::nexus::NexusDeps {
        keyring,
        transport: Arc::new(Premium),
        env: None,
    };
    let jobs = Jobs::new(Arc::new(Recording::default())).with_nexus(deps);
    let app = App::fixture(fixture, jobs);
    let mut h = Harness::builder()
        .with_size([1280.0, 1400.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(8);
    assert!(h.first_label(nexus_row::UNREAD).is_some());
    h.pick(nexus_row::TRY_AGAIN).click();
    until(&mut h, key_field_shown);
}

// ---------------------------------------------------------------------------------------------------------------
// The page as plain data

#[test]
fn the_bar_says_what_the_page_is_doing() {
    let bar = |config: Fetch<Config>| {
        Settings {
            folders: Folders::shown(
                State {
                    config,
                    fields: Vec::new(),
                },
                None,
            ),
            ..Settings::default()
        }
        .bar_view()
    };
    assert_eq!(
        bar(Fetch::Idle).status,
        (StatusKind::Run, STATE_READING.to_owned())
    );
    assert_eq!(bar(Fetch::Loading).status.0, StatusKind::Run);
    assert_eq!(
        bar(Fetch::Failed("no".to_owned())).status,
        (StatusKind::Err, STATE_UNREADABLE.to_owned())
    );
    assert_eq!(
        bar(Fetch::Ready(partial_config())).status,
        (StatusKind::Off, STATE_SAVES.to_owned())
    );
    let mut state = State::loaded(partial_config());
    if let Some(f) = state.field_mut(Key::Fallout3) {
        f.save = Save::Saving;
    }
    let mut page = Settings {
        folders: Folders::shown(state, None),
        ..Settings::default()
    };
    assert_eq!(
        page.bar_view().status,
        (StatusKind::Run, STATE_SAVING.to_owned())
    );
    page.tab = Tab::More;
    assert_eq!(page.bar_view().tab, Tab::More);
}

#[test]
fn the_ttw_row_is_installed_not_installed_or_not_known() {
    let mut page = Settings::default();
    let row = page.ttw_row();
    assert_eq!(
        row.extra,
        view::Extra::InstallTtw,
        "not read yet offers the install"
    );
    assert_eq!(row.folder.state, FolderState::Off);
    page.ttw_installed = Some(true);
    let row = page.ttw_row();
    assert_eq!(
        (row.extra, row.folder.state),
        (view::Extra::ShowTtw, FolderState::Ok)
    );
    assert_eq!(row.folder.why.as_deref(), Some(TTW_INSTALLED));
    assert!(row.folder.fixed && row.folder.key.is_none());
    page.ttw_installed = None;
    page.ttw_failed = true;
    let row = page.ttw_row();
    assert_eq!(
        (row.extra, row.folder.state),
        (view::Extra::ReadTtw, FolderState::Warn)
    );
}

#[test]
fn the_cache_row_follows_the_instance() {
    let none = Settings::default().cache_row();
    assert_eq!(none.folder.state, FolderState::Off);
    assert_eq!(none.folder.path, "");
    assert_eq!(none.folder.none, CACHE_NONE);
    let page = Settings::with(State::loaded(partial_config()));
    let row = page.cache_row();
    assert_eq!(row.folder.state, FolderState::Ok);
    assert_eq!(row.folder.path, cache_path());
    assert!(row.folder.fixed);
}

#[test]
fn the_more_tab_shows_the_display_and_the_channel_the_source_reports() {
    let ctx = egui::Context::default();
    theme::apply(
        &ctx,
        theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        },
    );
    let page = Settings {
        auto_check: Some(true),
        auto_check_pending: Some(false),
        ..Settings::default()
    }
    .with_parts(Arc::new(FakeParts::demo()));
    let snap = page.snapshot(&ctx);
    assert!(snap.dialog.is_none());
    let view::Body::General(_) = snap.body else {
        panic!("General is the first tab");
    };
    let more = page.more_view(&ctx);
    let on: Vec<bool> = more.look.iter().map(|r| r.on).collect();
    assert_eq!(on, [false, true, false]);
    assert!(
        !more.update.on,
        "the value on its way shows until the answer comes"
    );
    assert!(!more.update.dis);
    assert!(more.channel.0.ends_with(CHANNEL_READ_ONLY));
    assert!(more.look_open && more.updates_open && more.advanced_open);
    assert!(more.problem.is_none());
    let unread = Settings::default().more_view(&ctx);
    assert!(
        unread.update.dis,
        "the switch waits for the setting to be read"
    );
    assert_eq!(unread.channel.0, HINT_CHANNEL_STABLE);
}

#[test]
fn a_question_over_the_page_is_a_confirmation_that_deletes() {
    let ctx = egui::Context::default();
    let mut page = Settings {
        ask: Some(Ask::RemoveKey),
        ..Settings::default()
    };
    let confirm = page.snapshot(&ctx).dialog.expect("a question is asked");
    assert_eq!(confirm.title, NEXUS_REMOVE_TITLE);
    assert_eq!(confirm.ok, NEXUS_REMOVE_ACTION);
    assert!(confirm.danger);
    page.ask = Some(Ask::StartAgain);
    let confirm = page.snapshot(&ctx).dialog.expect("a question is asked");
    assert_eq!(confirm.title, RUN_SETUP_TITLE);
}

#[test]
fn the_update_check_commands_and_answers() {
    assert_eq!(parse_auto_check("update check at start: on\n"), Some(true));
    assert_eq!(parse_auto_check("update check at start: off"), Some(false));
    assert_eq!(parse_auto_check("something else"), None);
    assert_eq!(update_auto_command(None).words, ["update", "auto"]);
    assert_eq!(
        update_auto_command(Some(false)).words,
        ["update", "auto", "off"]
    );
    assert_eq!(
        update_auto_command(Some(true)).words,
        ["update", "auto", "on"]
    );
    assert_eq!(channel_hint(None), HINT_CHANNEL_STABLE);
    assert_eq!(channel_hint(Some(Channel::Stable)), HINT_CHANNEL_STABLE);
    assert_eq!(channel_hint(Some(Channel::Rolling)), HINT_CHANNEL_ROLLING);
    let silent = Output {
        code: Some(1),
        stdout: String::new(),
        stderr: " ".to_owned(),
    };
    assert_eq!(auto_check_failure(&silent), AUTO_CHECK_NOT_UNDERSTOOD);
}

#[test]
fn the_footer_says_what_a_key_check_found() {
    let status = |check: Option<&str>, premium, user: Option<&str>| KeyStatus {
        check: check.map(str::to_owned),
        is_premium: premium,
        user_name: user.map(str::to_owned),
        ..fixture_status()
    };
    assert_eq!(nexus_text(Op::Saving, &fixture_status()), NEXUS_SAVED);
    assert_eq!(nexus_text(Op::Clearing, &fixture_status()), NEXUS_CLEARED);
    assert_eq!(nexus_text(Op::Idle, &fixture_status()), "");
    assert_eq!(
        nexus_text(Op::Checking, &status(Some("refused"), None, None)),
        NEXUS_REFUSED_TOAST
    );
    assert_eq!(
        nexus_text(Op::Checking, &status(Some("offline"), None, None)),
        NEXUS_OFFLINE_TOAST
    );
    assert_eq!(
        nexus_text(Op::Checking, &status(None, Some(true), None)),
        NEXUS_CHECKED_PREMIUM
    );
    assert_eq!(
        nexus_text(Op::Checking, &status(None, Some(false), None)),
        NEXUS_CHECKED_FREE
    );
    assert_eq!(
        nexus_text(Op::Checking, &status(None, None, Some("Courier6"))),
        "Nexus Mods API key checked for Courier6."
    );
    assert_eq!(
        nexus_text(Op::Checking, &status(None, None, None)),
        "Nexus Mods API key checked for this key."
    );
}

#[test]
fn a_page_shown_again_reads_its_folders_again() {
    let exec = Arc::new(Reads::default());
    let mut h = window_on(
        "full",
        &exec,
        crate::picker::Picker::default(),
        &["config-list"],
    );
    let before = exec
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.first().map(String::as_str) == Some("config"))
        .count();
    h.state_mut().open(View::Page(PageId::Versions));
    h.run_steps(4);
    h.state_mut().open(View::Page(PageId::Settings));
    until(&mut h, |_| {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.first().map(String::as_str) == Some("config"))
            .count()
            > before
    });
}

#[test]
fn the_gallery_fixtures_are_the_states_of_the_demo() {
    let names: Vec<_> = fixtures().into_iter().map(|f| f.name).collect();
    for name in [
        "loading",
        "empty",
        "full",
        "error",
        "default",
        "storage-low",
        "bug-report",
    ] {
        assert!(names.contains(&name), "{name}");
    }
}

#[test]
fn the_game_rows_say_why_find_is_off_when_the_detection_is_not_here() {
    let rows = Settings::default().game_rows();
    let engine = crate::pages::shared::available(&raul_ui_model::pages::setup::detect_command());
    for row in rows.iter().filter(|row| row.folder.find) {
        assert_eq!(
            row.folder.find_off.as_deref(),
            (!engine).then_some(folders::FIND_NOT_HERE)
        );
    }
    assert!(rows.iter().any(|row| row.folder.find));
}
