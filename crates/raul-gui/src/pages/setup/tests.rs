// SPDX-License-Identifier: GPL-3.0-only
//! The setup wizard's tests.

use super::*;

const NEXT: &str = crate::ui::next_button::NEXT;
const BACK: &str = "Back";
const BROWSE: &str = "Browse for the folder";
const FIND: &str = "Look for it on the drives";
/// The Skip of the step nav.
const SKIP: &str = "Skip";
const TTW_SKIP: &str = SKIP;
const MODS_SKIP: &str = SKIP;
const MODS_CANCEL: &str = MODS_STOP;
const BUILD_NOW: &str = LOD_BUILD;
const STOP: &str = LOD_STOP;
const NEXUS_SAVE: &str = "Save";
const LATER: &str = SKIP;
const LABEL_GAME: &str = LABEL_GAME_FIND;
const ROW_STORAGE: &str = LABEL_STORAGE_FIND;
const TITLE_TTW: &str = TTW_TITLE;
use raul_ui_model::dialog::{NAME_MAX, NameError, Named};
use raul_ui_model::pages::setup::Missing;
const TITLE_PROFILE: &str = LABEL_PROFILES;
const ST_NOT_CHECKED: &str = "Not checked";

#[test]
fn the_engine_that_runs_without_a_package_is_built_in_or_built_from_source() {
    assert_eq!(engine_built_in(false), "Built in");
    assert_eq!(engine_built_in(true), "Built from source");
}
use crate::jobs::Jobs;
use crate::picker::{Picker, fake::Answers};
use crate::shell::App;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use nvmod_instance::NvmodInstance;
use raul_ui_service::Exec;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A finished `raul ttw` stream that succeeded.
const TTW_OK: &str = concat!(
    r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"success","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":["TaleOfTwoWastelands.esm"],"files":3,"staging":"/i/s","resumable":false,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":null}}"#,
    "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"success\",\"exit_code\":0,\"code\":null,\"message\":null,\"resumable\":false,\"changed\":true}"
);

/// A `raul ttw` stream the installer refused.
const TTW_REFUSED: &str = concat!(
    r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"refused","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":false,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":{"code":"refused","message":"The installer file is not a TTW package","ttwright_code":"refused"}}}"#,
    "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"refused\",\"exit_code\":2,\"code\":\"refused\",\"message\":\"The installer file is not a TTW package\",\"resumable\":false,\"changed\":false}"
);

/// The answer of `raul modlist install --dry-run --json` for a list of three Mods: one ready, two to download.
/// What the install run answers once the Mods are in.
const LIST_INSTALLED: &str = r#"{"list":"beautiful","profile":"Default","dry_run":false,"present":1,"steps":[{"position":0,"id":"a","name":"A","archive":"a.7z","place":"top","enabled":true,"result":"installed","why":null}],"missing":[],"elsewhere":[],"sort":null}"#;
/// `raul modlist show`: three Mods, the first two from Nexus and the third by hand.
const LIST_DOC: &str = r#"{"id":"beautiful","name":"Beautiful","description":"A test collection","requires":[],"groups":[],"mods":[{"id":"a","name":"Alpha Mod","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"a.7z","size":100}},{"id":"b","name":"Bravo Mod","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":2,"file":3,"file_name":"b.7z","size":200}},{"id":"c","name":"Charlie Mod","enabled":true,"source":{"type":"manual","url":"https://example.org/c","file_name":"c.7z"}}]}"#;
/// `raul modlist plan`: Alpha and Bravo are missing, Charlie is present.
const LIST_STATE: &str = r#"{"items":[{"position":1,"id":"a","state":"missing","acquire":null},{"position":2,"id":"b","state":"missing","acquire":null},{"position":3,"id":"c","state":"present","acquire":null}]}"#;
const LIST_PLAN: &str = r#"{"list":"beautiful","profile":"Default","dry_run":true,"present":0,"steps":[{"position":0,"id":"a","name":"A","archive":"a.7z","place":"top","enabled":true,"result":"would-install","why":null}],"missing":[{"id":"b"},{"id":"c"}],"elsewhere":[],"sort":null}"#;

/// Answers each command as `raul` does on success and records them.
#[derive(Default)]
struct Script {
    calls: Mutex<Vec<Vec<String>>>,
    /// What `raul ttw` prints; the success stream when empty.
    ttw: &'static str,
    /// The version `raul detect --folder` reads from the game, if any.
    version: Option<&'static str>,
    /// The Mods the Instance's profile has, and its name (Default when empty).
    mods: usize,
    profile: &'static str,
    /// The list has Tale of Two Wastelands among its Mods.
    list_needs_ttw: bool,
    /// The list sorts its Mods into two groups.
    list_grouped: bool,
}

impl Script {
    fn config(args: &[String]) -> String {
        let (key, value) = match args.get(1).map(String::as_str) {
            Some("set") => (args.get(2).cloned(), args.get(3).cloned()),
            _ => (None, None),
        };
        // A list answers with the folders the wizard needs, so Home does not send the player back to setup.
        let entries = key.map_or_else(
            || {
                r#"{"key":"game.newvegas","value":"/games/nv"},{"key":"storage.root","value":"/s"}"#
                    .to_owned()
            },
            |k| format!(r#"{{"key":"{k}","value":"{}"}}"#, value.unwrap_or_default()),
        );
        format!(
            r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{entries}]}}"#
        )
    }
}

impl Exec for Script {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let mut code = 0;
        let stdout = match args.first().map(String::as_str) {
            // `raul profile create` prints its profile as JSON.
            Some("profile") => {
                r#"{"schema_version":1,"name":"Default","instance":"/i","created":true}"#.to_owned()
            }
            Some("detect") if args.iter().any(|a| a == "--folder") => {
                let version = self
                    .version
                    .map_or_else(|| "null".to_owned(), |v| format!("\"{v}\""));
                format!(
                    r#"[{{"game":"new-vegas","path":"/games/new","storefront":"Steam","version":{version},"supported_version":true,"missing_dlc":[]}}]"#
                )
            }
            Some("detect") => "[]".to_owned(),
            Some("config") => Self::config(args),
            Some("space") => {
                r#"{"folder":"/s","free_bytes":150000000000,"total_bytes":500000000000}"#.to_owned()
            }
            Some("modlist") if args.get(1).map(String::as_str) == Some("show") => {
                if self.list_needs_ttw {
                    LIST_DOC.replace(
                        r#""mods":["#,
                        r#""mods":[{"id":"t","name":"Wasteland Tool","enabled":true,"source":{"type":"tool","tool":"ttw"}},"#,
                    )
                } else if self.list_grouped {
                    LIST_DOC
                        .replace(
                            r#""groups":[]"#,
                            r#""groups":[{"id":"f","title":"Foundations"},{"id":"v","title":"Visuals"}]"#,
                        )
                        .replace(r#"{"id":"a","#, r#"{"id":"a","group":"f","#)
                        .replace(r#"{"id":"b","#, r#"{"id":"b","group":"v","#)
                        .replace(r#"{"id":"c","#, r#"{"id":"c","group":"v","#)
                } else {
                    LIST_DOC.to_owned()
                }
            }
            Some("modlist") if args.get(1).map(String::as_str) == Some("plan") => {
                LIST_STATE.to_owned()
            }
            Some("modlist") if args.iter().any(|a| a == "--dry-run") => LIST_PLAN.to_owned(),
            Some("modlist") => LIST_INSTALLED.to_owned(),
            Some("mods") => {
                let rows: Vec<String> = (0..self.mods)
                    .map(|i| {
                        format!(
                            r#"{{"position":{i},"name":"M{i}","state":"enabled","kind":"mod","installed":true}}"#
                        )
                    })
                    .collect();
                let profile = if self.profile.is_empty() {
                    "Default"
                } else {
                    self.profile
                };
                format!(r#"{{"profile":"{profile}","mods":[{}]}}"#, rows.join(","))
            }
            Some("lod") if args.get(1).map(String::as_str) == Some("estimate") => {
                r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#.to_owned()
            }
            Some("ttw") => {
                let stream = if self.ttw.is_empty() {
                    TTW_OK
                } else {
                    self.ttw
                };
                if stream == TTW_REFUSED {
                    code = 2;
                }
                stream.to_owned()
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

/// Nexus with no key stored and no network: the wizard checks the Nexus key, and a test never reaches the real
/// keyring (which can block on a keychain) or the network.
/// A Nexus whose keyring keeps the key it is given, and whose account answers as a Premium member.
fn keyed_nexus(key: Option<&str>) -> raul_ui_service::nexus::NexusDeps {
    struct KeyRing(std::sync::Mutex<Option<String>>);
    impl raul_core::nexus::KeyStore for KeyRing {
        fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
            let kept = self.0.lock().unwrap().clone();
            Ok(kept.map(|k| raul_core::nexus::Secret::new(&k).unwrap()))
        }
        fn set(&self, key: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
            *self.0.lock().unwrap() = Some(key.expose().to_owned());
            Ok(())
        }
        fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
            *self.0.lock().unwrap() = None;
            Ok(())
        }
    }
    struct Premium;
    impl raul_core::nexus::Transport for Premium {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Ok(raul_core::nexus::Response {
                status: 200,
                headers: Vec::new(),
                body:
                    r#"{"user_id":7,"name":"Courier Six","is_premium":true,"is_supporter":false}"#
                        .to_owned(),
            })
        }
    }
    raul_ui_service::nexus::NexusDeps {
        keyring: Arc::new(KeyRing(std::sync::Mutex::new(key.map(str::to_owned)))),
        transport: Arc::new(Premium),
        env: None,
    }
}

fn no_nexus() -> raul_ui_service::nexus::NexusDeps {
    struct NoKey;
    impl raul_core::nexus::KeyStore for NoKey {
        fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
            Ok(None)
        }
        fn set(&self, _: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
            Err(raul_core::nexus::KeyError::Unavailable(
                "no keyring in tests".into(),
            ))
        }
        fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
            Ok(())
        }
    }
    struct Offline;
    impl raul_core::nexus::Transport for Offline {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Err(raul_core::nexus::TransportError("offline in tests".into()))
        }
    }
    raul_ui_service::nexus::NexusDeps {
        keyring: Arc::new(NoKey),
        transport: Arc::new(Offline),
        env: None,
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
    "mods-list",
    "modlist-preview",
    "modlist-install",
    "lod-estimate",
    "lod-settings-set",
    "lod-settings-show",
];

fn harness_with(state: State, exec: &Arc<Script>, picker: Picker) -> Harness<'static, App> {
    harness_nexus(state, exec, picker, no_nexus())
}

/// A window whose Nexus answers with `nexus`.
fn harness_nexus(
    state: State,
    exec: &Arc<Script>,
    picker: Picker,
    nexus: raul_ui_service::nexus::NexusDeps,
) -> Harness<'static, App> {
    let mut app = App::fixture(
        Fixture::new("flow", Setup::with(state)),
        Jobs::new(exec.clone()).scripted(SCRIPTED).with_nexus(nexus),
    );
    app.shell_mut().picker = picker;
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    // The scripted jobs answer on their own threads and repaint when they do: wait on that, not on a step count.
    settle(&mut h);
    h
}

/// A window whose dialog answers `reply` at once.
fn harness(state: State, exec: &Arc<Script>) -> Harness<'static, App> {
    harness_with(
        state,
        exec,
        Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
    )
}

/// Runs frames until the jobs have ended and the page has taken their answers.
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..4 {
        h.run_steps(4);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
    }
    h.run_steps(4);
}

/// Presses `label` and lets what it started finish.
fn press(h: &mut Harness<'static, App>, label: &str) {
    h.run_steps(2);
    scroll_to(h, label);
    h.get_by_label(label).click();
    settle(h);
}

/// [`scroll_to`] for the `nth` node called `label`.
fn scroll_nth(h: &mut Harness<'static, App>, label: &str, nth: usize) {
    let scrolled = h.query_all_by_label(label).nth(nth).is_some_and(|node| {
        let far = node.rect().max.y > OUT_OF_VIEW;
        if far {
            node.scroll_to_me();
        }
        far
    });
    h.run_steps(if scrolled { 12 } else { 2 });
}

/// Below this a node is under the bottom of the 800 point window and has to be scrolled to.
const OUT_OF_VIEW: f32 = 770.0;

/// Scrolls the node called `label` into view: a step taller than the window scrolls, with Back and Next after it.
fn scroll_to(h: &mut Harness<'static, App>, label: &str) {
    let scrolled = h.query_all_by_label(label).next().is_some_and(|node| {
        let far = node.rect().max.y > OUT_OF_VIEW;
        if far {
            node.scroll_to_me();
        }
        far
    });
    // The scroll animates; the click is aimed at the rest.
    h.run_steps(if scrolled { 12 } else { 2 });
}

/// Presses Browse and waits for the dialog's answer, which comes from a thread of its own and is no job, so
/// [`settle`] does not wait for it; then lets what the answer started finish.
/// Browse opens the picker dialog; its "Other folder…" row opens the system dialog, and a folder it answers is
/// selected in the picker dialog again, where "Use this folder" saves it.
fn browse(h: &mut Harness<'static, App>) {
    h.run_steps(2);
    h.get_by_label(BROWSE).click();
    h.run_steps(2);
    h.get_by_label(OTHER_FOLDER).click();
    h.run_steps(2);
    crate::picker::fake::until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    settle(h);
    if h.query_by_label(USE_FOLDER).is_some() {
        h.get_by_label(USE_FOLDER).click();
    }
    settle(h);
}

/// Whether the last frame painted text containing `needle`: the cards of a choice paint their words.
fn painted(h: &Harness<'static, App>, needle: &str) -> bool {
    crate::ui::testing::texts(h)
        .iter()
        .any(|(text, _)| text.contains(needle))
}

/// Whether the window says `text`: in a node, or in text a component paints.
fn says(h: &Harness<'static, App>, text: &str) -> bool {
    shows(h, text)
}

/// What the field called `label` holds.
fn field_value(h: &Harness<'static, App>, label: &str) -> Option<String> {
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, label)
        .accesskit_node()
        .value()
}

/// Presses Next and says whether `still` is on screen after it: the step did not go on.
fn next_stays(h: &mut Harness<'static, App>, still: &str) -> bool {
    h.run_steps(2);
    scroll_to(h, NEXT);
    h.get_all_by_label(NEXT).next().unwrap().click();
    h.run_steps(4);
    shows(h, still)
}

/// Opens the menu of the Nexus account row and picks `entry`.
fn nexus_menu(h: &mut Harness<'static, App>, entry: &str) {
    h.run_steps(2);
    h.get_by_label(crate::pages::parts::nexus_row::MENU_TITLE)
        .click();
    h.run_steps(4);
    h.get_by_label(entry).click();
    settle(h);
}

#[allow(dead_code)]
fn dump(h: &Harness<'static, App>) {
    for n in h.query_all_by_label_contains("") {
        eprintln!(
            "{:?} {:?} {:?} {:?}",
            n.accesskit_node().role(),
            n.accesskit_node().label(),
            n.accesskit_node().value(),
            n.rect()
        );
    }
}

fn configured(storage: &str) -> State {
    State::opened(
        Config::with(
            "/c",
            &[(Key::NewVegas, "/games/nv"), (Key::StorageRoot, storage)],
        ),
        None,
    )
}

/// Whether a recorded command line starts with these words.
fn starts(call: &[String], words: &[&str]) -> bool {
    call.len() >= words.len() && call.iter().zip(words).all(|(a, b)| a == b)
}

fn calls(exec: &Arc<Script>) -> Vec<Vec<String>> {
    exec.calls.lock().unwrap().clone()
}

fn made(step: Step) -> State {
    State {
        step,
        instance_step: InstanceStep::Made,
        ..configured("/s")
    }
}

#[test]
fn a_failed_build_says_why_and_a_missing_result_is_not_a_success() {
    let failed = far_outcome(&Ok(Output {
        code: Some(1),
        stdout: String::new(),
        stderr: "lodwright stopped\n".into(),
    }));
    assert_eq!(failed, Far::Failed("lodwright stopped".into()));
    assert_eq!(
        far_outcome(&Err("not started".into())),
        Far::Failed("not started".into())
    );
    assert!(matches!(
        far_outcome(&Ok(Output {
            code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
        })),
        Far::Failed(_)
    ));
}

#[test]
fn a_stopped_build_leaves_the_step_undecided() {
    let stopped = far_outcome(&Ok(Output {
        code: Some(4),
        stdout: r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"result","result":{"schema_version":1,"contract":"raul-lod-result","status":"cancelled","up_to_date":false,"dry_run":false,"mod":null,"files":null,"worlds":[],"lodwright":null,"error":{"code":"cancelled","message":"stopped"}}}"#
            .into(),
        stderr: String::new(),
    }));
    assert_eq!(
        stopped,
        Far::Undecided,
        "Later and Build now are offered again"
    );
}

#[test]
fn what_the_wizard_remembers_goes_to_the_state_file_and_comes_back() {
    let mut stored = crate::store::AppState::default();
    stored.shared.setup = Progress {
        step: Step::Lod,
        ttw: Choice::Skipped,
        lod: Choice::Undecided,
        profile: Some("Mine".into()),
        starting: Some(Starting::Empty),
        started: true,
        left: false,
        finished: false,
        mods_later: false,
    };
    let mut page = Setup::default();
    page.restore(&stored);
    // Before the settings are read the wizard keeps what it was given, so a save never wipes it.
    let mut out = crate::store::AppState::default();
    page.capture(&mut out);
    assert_eq!(out.shared.setup, stored.shared.setup);
    // Once it runs it saves where it stands.
    page.state = State {
        step: Step::Done,
        ttw: Choice::Skipped,
        far: Far::Later,
        starting: Starting::Empty,
        ..configured("/s")
    };
    page.capture(&mut out);
    assert_eq!(out.shared.setup.step, Step::Done);
    assert_eq!(out.shared.setup.ttw, Choice::Skipped);
    assert_eq!(out.shared.setup.lod, Choice::Skipped);
    assert_eq!(out.shared.setup.starting, Some(Starting::Empty));
    let json = serde_json::to_string(&out).unwrap();
    let read: crate::store::AppState = serde_json::from_str(&json).unwrap();
    assert_eq!(read.shared.setup, out.shared.setup);
}

/// The row of the Mod called `name`: its button, as the name is said again in the row's text.
fn row_of(h: &Harness<'static, crate::shell::App>, name: &str) -> Option<()> {
    h.query_all_by_label(name)
        .any(|n| n.accesskit_node().role() == eframe::egui::accesskit::Role::Button)
        .then_some(())
}

/// The picker row of the game copy the scan finds.
const COPY_ROW: &str = "Fallout: New Vegas · Steam";

/// Whether a radio button called exactly `name` is shown: a row of the picker.
fn row_shown(h: &Harness<'static, App>, name: &str) -> bool {
    h.query_all_by_role_and_label(egui::accesskit::Role::RadioButton, name)
        .next()
        .is_some()
}

/// The Mods step of a profile that was read, so the list of its Mods is read as it is in the wizard.
fn listed() -> State {
    State {
        existing: Fetch::Ready(Existing {
            profile: "Default".to_owned(),
            mods: 0,
        }),
        ..made(Step::Mods)
    }
}

#[test]
fn the_mods_step_lists_every_mod_of_the_collection_with_its_state() {
    let exec = Arc::new(Script::default());
    let mut h = harness(listed(), &exec);
    h.run_steps(4);
    settle(&mut h);
    for name in ["Alpha Mod", "Bravo Mod", "Charlie Mod"] {
        assert!(
            row_of(&h, name).is_some(),
            "{name} is listed on the Mods step"
        );
    }
    assert!(
        h.query_all_by_label_contains("1 of 3").next().is_some(),
        "the group counts the Mods the Profile has"
    );
}

#[test]
fn the_mods_step_filters_its_list_like_the_collections_page() {
    let exec = Arc::new(Script::default());
    let mut h = harness(listed(), &exec);
    h.run_steps(4);
    settle(&mut h);
    h.get_by_label("Present 1").click();
    settle(&mut h);
    assert!(row_of(&h, "Charlie Mod").is_some());
    assert!(
        row_of(&h, "Bravo Mod").is_none(),
        "a Mod that is not present is filtered out"
    );
}

#[test]
fn a_saved_key_shows_a_mask_with_replace_and_remove_and_no_empty_field() {
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(
        made(Step::Mods),
        &exec,
        Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
        keyed_nexus(Some("saved-test-key-123456")),
    );
    h.run_steps(4);
    settle(&mut h);
    assert!(
        h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .is_none(),
        "no empty key field while a key is saved"
    );
    assert!(
        h.query_by_label(crate::pages::parts::nexus_row::MENU_TITLE)
            .is_some(),
        "the account row has its menu"
    );
    h.get_by_label(crate::pages::parts::nexus_row::MENU_TITLE)
        .click();
    h.run_steps(4);
    assert!(
        h.query_by_label(crate::pages::parts::nexus_row::REPLACE_KEY)
            .is_some()
    );
    assert!(
        h.query_by_label(crate::pages::parts::nexus_row::REMOVE_KEY)
            .is_some()
    );
}

#[test]
fn replacing_a_saved_key_shows_the_field_and_cancel_brings_the_mask_back() {
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(
        made(Step::Mods),
        &exec,
        Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
        keyed_nexus(Some("saved-test-key-123456")),
    );
    h.run_steps(4);
    settle(&mut h);
    nexus_menu(&mut h, crate::pages::parts::nexus_row::REPLACE_KEY);
    assert!(
        h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .is_some(),
        "Replace shows the field"
    );
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert!(
        h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .is_none(),
        "Cancel shows the mask again"
    );
}

#[test]
fn the_key_field_sits_between_the_words_and_save() {
    let exec = Arc::new(Script::default());
    let mut h = harness(made(Step::Mods), &exec);
    h.run_steps(4);
    settle(&mut h);
    let field = h
        .get_by_role(eframe::egui::accesskit::Role::PasswordInput)
        .rect();
    let save = h.get_by_label("Save").rect();
    let get = h.get_by_label("Get your key").rect();
    assert!(
        field.width() > 0.0,
        "the field has a width of its own; its least width is the NexusRow test's"
    );
    assert!(
        get.right() <= field.left(),
        "the words and the link are before the field"
    );
    assert!(save.left() >= field.right(), "Save is the last in the row");
}

#[test]
fn saving_a_key_checks_the_account_so_premium_shows() {
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(
        made(Step::Mods),
        &exec,
        Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
        keyed_nexus(None),
    );
    h.run_steps(4);
    settle(&mut h);
    h.get_by_role(eframe::egui::accesskit::Role::PasswordInput)
        .click();
    h.get_by_role(eframe::egui::accesskit::Role::PasswordInput)
        .type_text("typed-test-key-123456");
    press(&mut h, "Save");
    assert!(
        h.query_by_label(crate::pages::parts::nexus_row::MENU_TITLE)
            .is_some(),
        "after the save the key is shown as saved"
    );
    assert!(
        h.query_by_label_contains("Courier Six").is_some(),
        "the account of the key is checked after the save"
    );
    assert!(h.query_by_label("Premium").is_some());
}

#[test]
fn the_mods_page_says_why_the_list_could_not_be_read() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_plan: Fetch::Failed("the list is not in this Instance".to_owned()),
        ..made(Step::Mods)
    };
    let mut h = harness(state, &exec);
    h.run_steps(4);
    settle(&mut h);
    assert!(
        painted(&h, "the list is not in this Instance"),
        "the reason is under the sentence"
    );
}

#[test]
fn the_mods_page_reads_the_list_and_says_so_until_it_has_it() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_plan: Fetch::Loading,
        ..made(Step::Mods)
    };
    let mut h = harness(state, &exec);
    h.run_steps(4);
    settle(&mut h);
    assert!(h.query_by_label_contains("Reading the list").is_some());
}

#[test]
fn the_mods_page_says_the_mods_are_being_put_in_while_the_install_runs() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_install: Fetch::Loading,
        ..made(Step::Mods)
    };
    let mut h = harness(state, &exec);
    h.run_steps(4);
    settle(&mut h);
    assert!(
        h.query_by_label_contains("The Mods are being put in")
            .is_some()
    );
}

#[test]
fn the_wizard_walks_its_steps_names_the_profile_and_opens_home() {
    let storage = std::env::temp_dir().join("raul-setup-test-does-not-exist");
    let storage = storage.to_string_lossy().into_owned();
    let exec = Arc::new(Script::default());
    let mut h = harness(configured(&storage), &exec);
    press(&mut h, START);
    // The stepper carries the step; the page has no header of its own.
    assert!(h.query_by_label("Setup steps").is_some());
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Label, "Game")
            .is_some(),
        "Game is the step on show"
    );
    press(&mut h, NEXT);
    // Storage: the free space was read, and the step goes on.
    press(&mut h, NEXT);
    press(&mut h, SET_UP_ENGINE);
    for _ in 0..200 {
        if calls(&exec).len() >= 5 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        h.run_steps(2);
    }
    settle(&mut h);
    press(&mut h, NEXT);
    // TTW: skip it; Skip goes on at once.
    press(&mut h, TTW_SKIP);
    // Profile: the Beautiful list is chosen from the start; Next puts in what is in the downloads folder.
    press(&mut h, NEXT);
    // The Beautiful card goes on to its Mods step: the list is installed there.
    if h.query_by_label_contains("Install 1 mod").is_some() {
        h.query_by_label_contains("Install 1 mod")
            .expect("the Install button of the Mods step")
            .click();
        settle(&mut h);
        press(&mut h, NEXT);
        eprintln!("=== after next");
        dump(&h);
    }
    assert_eq!(h.state().profiles().active().name, "Beautiful");
    // LOD: later, which goes on to the summary.
    press(&mut h, LATER);
    press(&mut h, FINISH);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    let calls = calls(&exec);
    let instance = format!("{storage}/instance");
    let ran: Vec<&Vec<String>> = calls
        .iter()
        .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
        .collect();
    assert_eq!(
        ran[0],
        &[
            "init",
            "--base",
            "/games/nv",
            "--instance",
            instance.as_str()
        ]
    );
    assert_eq!(
        ran[1],
        &[
            "profile",
            "create",
            "--name",
            "Default",
            "--instance",
            instance.as_str()
        ]
    );
    assert_eq!(
        ran[2],
        &["target", "nv-rs", "--instance", instance.as_str()]
    );
    assert!(
        calls.iter().any(|c| c[0] == "space"),
        "the Storage step read the free space: {calls:?}"
    );
    assert!(
        calls.iter().any(|c| c[0] == "detect"),
        "the TTW step looked for Fallout 3: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|c| starts(c, &["modlist", "fill", "beautiful"])
                && c.contains(&"--profile".to_owned())
                && !c.contains(&"--dry-run".to_owned())),
        "the Mod list was put in: {calls:?}"
    );
}

#[test]
fn setup_has_no_skip_button_and_can_still_be_left() {
    let exec = Arc::new(Script::default());
    let mut h = harness(configured("/s"), &exec);
    h.run_steps(4);
    assert!(h.query_by_label("Skip setup").is_none());
    // The demo has no way out but its Reset; here the number keys and the palette stay, and Home opens.
    h.key_press(egui::Key::Num1);
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
}

#[test]
fn welcome_has_no_step_bar_and_the_top_bar_says_only_setup() {
    let exec = Arc::new(Script::default());
    let h = harness(configured("/s"), &exec);
    assert!(h.query_by_label_contains("Setup steps").is_none());
    assert!(h.query_by_label_contains("Setup · step").is_none());
    assert!(h.query_all_by_label("Setup").next().is_some());
}

#[test]
fn the_step_bar_names_the_visible_steps_and_counts_them_without_welcome() {
    let exec = Arc::new(Script::default());
    // The Beautiful list has mods: the Mods step is one of the eight after Welcome.
    let mut h = harness(made(Step::Game), &exec);
    h.run_steps(4);
    let names = |h: &Harness<'static, App>| -> Vec<String> {
        [
            "Game", "Storage", "Engine", "TTW", "Profile", "Mods", "LOD", "Done",
        ]
        .iter()
        .filter(|name| {
            h.query_by_role_and_label(egui::accesskit::Role::Label, name)
                .is_some()
                || h.query_by_role_and_label(egui::accesskit::Role::Button, name)
                    .is_some()
        })
        .map(|name| (*name).to_owned())
        .collect()
    };
    assert_eq!(
        names(&h),
        [
            "Game", "Storage", "Engine", "TTW", "Profile", "Mods", "LOD", "Done"
        ],
        "eight steps after Welcome"
    );
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Label, "Game")
            .is_some(),
        "Game is the step on show"
    );
    // An Empty profile has no mods: no Mods step, so seven steps and the Profile step is number five.
    let state = State {
        starting: Starting::Empty,
        ..made(Step::Profile)
    };
    let mut h = harness(state, &exec);
    h.run_steps(4);
    assert!(
        !names(&h).contains(&"Mods".to_owned()),
        "an Empty profile has no Mods step"
    );
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Label, "Profile")
            .is_some(),
        "Profile is the step on show"
    );
}

#[test]
fn the_wizards_bars_are_the_demos_logo_and_setup_chip_and_setup_or_working() {
    let exec = Arc::new(Script::default());
    let mut h = harness(made(Step::Game), &exec);
    h.run_steps(4);
    // The demo's top bar during setup: the brand and a Setup chip, no step line.
    assert!(h.query_by_label_contains("Setup · step").is_none());
    for gone in ["Play", "About", "Search (Ctrl K)", "Back (Alt+Left)"] {
        assert!(
            h.query_by_label(gone).is_none(),
            "{gone} is not in the top or status bar during setup"
        );
    }
    // The Engine step of the stepper is under the top bar, not in it.
    assert!(
        h.query_all_by_label("Engine")
            .all(|n| n.rect().top() >= crate::ui::top_bar::ROW_H),
        "Engine is not in the top bar"
    );
    assert!(
        h.query_all_by_role_and_label(egui::accesskit::Role::Label, crate::ui::top_bar::SETUP)
            .any(|n| n.rect().bottom() <= crate::ui::top_bar::ROW_H),
        "the Setup chip in the top bar"
    );
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Main, "Setup")
            .is_some(),
        "the page area is called Setup"
    );
}

#[test]
fn browse_saves_the_folder_picked_and_a_cancelled_dialog_changes_nothing() {
    let exec = Arc::new(Script::default());
    let asked = Arc::new(Answers::new(Reply::Chosen("/games/new".into())));
    let mut h = harness_with(
        State {
            step: Step::Game,
            ..State::opened(Config::with("/c", &[]), None)
        },
        &exec,
        Picker::with(asked.clone()),
    );
    browse(&mut h);
    let sent = calls(&exec);
    assert!(
        sent.iter()
            .any(|c| starts(c, &["config", "set", "game.newvegas", "/games/new"])),
        "the folder is saved like a typed one: {sent:?}"
    );
    assert_eq!(asked.asked.lock().unwrap()[0].title, DIALOG_GAME);
    assert_eq!(
        h.get_by_role_and_label(egui::accesskit::Role::TextInput, LABEL_GAME)
            .accesskit_node()
            .value()
            .as_deref(),
        Some("/games/new"),
        "the folder's own field shows the folder that was picked"
    );

    let exec = Arc::new(Script::default());
    let mut h = harness(
        State {
            step: Step::Game,
            ..State::opened(Config::with("/c", &[]), None)
        },
        &exec,
    );
    browse(&mut h);
    assert!(
        !calls(&exec).iter().any(|c| c[0] == "config"),
        "Cancel changes nothing"
    );
}

#[test]
fn the_path_is_typed_in_the_folders_own_field_and_saved_on_enter() {
    let exec = Arc::new(Script::default());
    let mut h = harness_with(
        State {
            step: Step::Game,
            ..State::opened(Config::with("/c", &[]), None)
        },
        &exec,
        Picker::default(),
    );
    h.run_steps(4);
    let field = || (egui::accesskit::Role::TextInput, LABEL_GAME);
    let (role, label) = field();
    h.get_by_role_and_label(role, label).focus();
    h.run_steps(2);
    h.get_by_role_and_label(role, label)
        .type_text("/games/typed");
    h.run_steps(2);
    assert!(
        !calls(&exec)
            .iter()
            .any(|c| c[0] == "config" && c.get(1).is_some_and(|w| w == "set")),
        "typing alone saves nothing"
    );
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    let sent = calls(&exec);
    assert!(
        sent.iter()
            .any(|c| starts(c, &["config", "set", "game.newvegas", "/games/typed"])),
        "Enter saves the typed folder: {sent:?}"
    );
}

#[test]
fn the_game_row_says_the_version_read_from_the_game_and_leaves_it_out_when_unknown() {
    for (version, line) in [
        (Some("1.4.0.525"), Some("Version 1.4.0.525 · all DLC found")),
        (None, Some("All DLC found")),
    ] {
        let exec = Arc::new(Script {
            version,
            ..Script::default()
        });
        let mut h = harness_with(
            State {
                step: Step::Game,
                ..State::opened(Config::with("/c", &[]), None)
            },
            &exec,
            Picker::with(Arc::new(Answers::new(Reply::Chosen("/games/new".into())))),
        );
        browse(&mut h);
        settle(&mut h);
        let sent = calls(&exec);
        assert!(
            sent.iter()
                .any(|c| c[0] == "detect" && c.contains(&"--folder".to_owned())),
            "{sent:?}"
        );
        assert!(line.is_some_and(|l| h.query_all_by_label_contains(l).next().is_some()));
        if version.is_none() {
            assert!(h.query_by_label_contains("Version").is_none());
        }
    }
}

fn ttw_state() -> State {
    State {
        ttw_package: Field::new(Key::TtwPackage, Some("/downloads/ttw.7z")),
        fallout3: Field::new(Key::Fallout3, Some("/games/fo3")),
        space: Fetch::Ready(150 * GB),
        ..made(Step::Ttw)
    }
}

#[test]
fn add_ttw_runs_the_install_on_the_instance_and_ends_in_ttw_added() {
    let exec = Arc::new(Script::default());
    let mut h = harness(ttw_state(), &exec);
    press(&mut h, TTW_ADD);
    let sent = calls(&exec);
    assert!(
        sent.iter().any(|c| c[0] == "ttw"
            && c.contains(&"--instance".to_owned())
            && !c.contains(&"--dry-run".to_owned())),
        "the real install ran: {sent:?}"
    );
    assert!(
        h.query_all_by_label(ST_ADDED).next().is_some(),
        "the row says it is installed"
    );
    assert_eq!(
        h.state_mut().shell_mut().status.as_deref(),
        Some(BAN_TTW_ADDED)
    );
    // The step can go on: Next, with TTW.
    assert!(h.query_by_label(NEXT).is_some());
}

#[test]
fn a_refused_ttw_install_says_why_and_leaves_the_choice_open_with_skip_still_there() {
    let exec = Arc::new(Script {
        ttw: TTW_REFUSED,
        ..Script::default()
    });
    let mut h = harness(ttw_state(), &exec);
    press(&mut h, TTW_ADD);
    assert!(
        says(&h, "The installer file is not a TTW package"),
        "the reason is on the step"
    );
    assert!(h.query_by_label(TTW_TRY_AGAIN).is_some());
    press(&mut h, TTW_SKIP);
    assert!(
        shows(&h, LABEL_PROFILES),
        "Skip went on to the Profile step"
    );
}

#[test]
fn the_ttw_page_progress_and_cancel_are_shared_with_the_wizard() {
    let mut page = Setup::with(ttw_state());
    page.state.ttw_run = TtwRun::Installing(Some(40), "Building archives".into());
    assert!(page.busy());
    assert_eq!(page.state.missing(), Some(Missing::TtwInstalling));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            App::fixture(
                Fixture::new("ttw-installing", page),
                Jobs::new(Arc::new(Script::default())),
            )
        });
    h.run_steps(4);
    assert!(h.query_by_label_contains("Building archives").is_some());
    assert!(h.query_by_label(TTW_CANCEL).is_some());
    assert!(
        h.get_by_label(NEXT).accesskit_node().is_disabled(),
        "Next is held while the install runs"
    );
    // Back waits for the install: pressed, it leaves the step where it is.
    h.get_by_label(BACK).click();
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Building archives").is_some(),
        "the install is still on screen"
    );
}

#[test]
fn an_empty_profile_puts_nothing_in_and_the_list_card_says_what_is_left_to_download() {
    let exec = Arc::new(Script::default());
    let mut h = harness(made(Step::Profile), &exec);
    h.run_steps(4);
    settle(&mut h);
    // 3 Mods: one with an archive ready, two to download from Nexus; the card says exactly that.
    for fact in ["3 mods", "1 ready in your downloads", "2 to download"] {
        assert!(painted(&h, fact), "the Beautiful card says {fact}");
    }
    assert!(
        !painted(&h, "Tested stable"),
        "no test result says it is stable"
    );
    h.get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
        .click();
    settle(&mut h);
    press(&mut h, NEXT);
    assert!(
        !calls(&exec)
            .iter()
            .any(|c| c[0] == "modlist" && !is_read(c) && !c.contains(&"--dry-run".to_owned())),
        "nothing is put in for Empty"
    );
    assert_eq!(h.state().profiles().active().name, FIRST_PROFILE);
}

#[test]
fn the_quality_choice_writes_the_real_setting_and_reads_the_estimate_again() {
    let exec = Arc::new(Script::default());
    let page = Setup::with(made(Step::Lod)).with_quality(
        Some(Preset::Balanced),
        parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#).ok(),
    );
    let app = App::fixture(
        Fixture::new("lod", page),
        Jobs::new(exec.clone())
            .scripted(SCRIPTED)
            .with_nexus(no_nexus()),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    assert!(shows(&h, "About 15 min · 2.2 GB"));
    press(&mut h, "High");
    // The eight writes follow one another, one frame apart; the estimate is read after the last.
    for _ in 0..200 {
        if calls(&exec).iter().any(|c| starts(c, &["lod", "estimate"])) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        h.run_steps(2);
    }
    settle(&mut h);
    let sent = calls(&exec);
    assert!(
        sent.iter().any(|c| starts(
            c,
            &["lod", "settings", "set", "levels.4.diffuse_size", "1024"]
        )),
        "the texture size the build reads was set: {sent:?}"
    );
    assert!(
        sent.iter().any(|c| starts(c, &["lod", "estimate"])),
        "the estimate was read again: {sent:?}"
    );
}

#[test]
fn pressing_a_profile_card_keeps_the_list_that_was_read() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_plan: Fetch::Ready(beautiful_plan()),
        ..made(Step::Profile)
    };
    let mut h = harness(state, &exec);
    for card in ["Empty", "Beautiful"] {
        h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
            .click();
        settle(&mut h);
    }
    assert!(
        painted(&h, "332 mods") && painted(&h, "330 to download"),
        "the Beautiful card says what it said before"
    );
    assert!(
        !calls(&exec).iter().any(|c| c[0] == "modlist"),
        "the list was not read again: {:?}",
        calls(&exec)
    );
}

#[test]
fn a_taken_profile_name_holds_next_and_says_so() {
    let exec = Arc::new(Script::default());
    let mut taken = State {
        starting: Starting::Empty,
        profile: FIRST_PROFILE.into(),
        ..made(Step::Profile)
    };
    taken.other_profiles = vec![FIRST_PROFILE.into()];
    let mut h = harness(taken, &exec);
    h.run_steps(4);
    assert!(
        shows(&h, "A profile with that name exists."),
        "the step says the name is taken"
    );
    assert!(
        next_stays(&mut h, LABEL_PROFILES),
        "Next does not go on with a taken name"
    );
}

#[test]
fn an_instance_left_on_the_games_own_extender_is_pointed_at_the_engine() {
    // A storage folder whose Instance exists but never had its target set.
    let storage = nvmod_testkit::TempDir::new("gui-setup-vanilla-engine");
    let instance = storage.path().join("instance");
    std::fs::create_dir_all(&instance).unwrap();
    std::fs::write(
        instance.join("nvmod-instance.json"),
        r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"vanilla"}"#,
    )
    .unwrap();
    let storage = storage.path().to_string_lossy().into_owned();
    let exec = Arc::new(Script::default());
    let mut h = harness(configured(&storage), &exec);
    for label in [START, NEXT, NEXT] {
        press(&mut h, label);
    }
    h.get_by_label(SET_UP_ENGINE).click();
    for _ in 0..200 {
        let done = calls(&exec).iter().any(|c| c[0] == "target");
        if done {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        h.run_steps(2);
    }
    let calls = calls(&exec);
    let writes: Vec<_> = calls
        .iter()
        .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
        .collect();
    assert_eq!(
        writes,
        [&vec![
            "target".to_owned(),
            "nv-rs".into(),
            "--instance".into(),
            format!("{storage}/instance")
        ]],
        "only the target is set: the Instance exists already"
    );
}

#[test]
fn an_instance_made_for_another_folder_is_reported_and_not_pointed_at_the_engine() {
    // An Instance whose record names a base copy other than the game folder: it is shown, and left alone.
    let storage = nvmod_testkit::TempDir::new("gui-setup-other-folder");
    let instance = storage.path().join("instance");
    std::fs::create_dir_all(&instance).unwrap();
    std::fs::write(
        instance.join("nvmod-instance.json"),
        r#"{"schema_version":2,"base":"/games/old","storefront":"steam","target":"vanilla"}"#,
    )
    .unwrap();
    let storage = storage.path().to_string_lossy().into_owned();
    let exec = Arc::new(Script::default());
    let mut h = harness(configured(&storage), &exec);
    for label in [START, NEXT, NEXT] {
        press(&mut h, label);
    }
    h.get_by_label(SET_UP_ENGINE).click();
    settle(&mut h);
    assert!(
        !calls(&exec).iter().any(|c| c[0] == "target"),
        "the Instance is not pointed at the engine"
    );
    assert!(
        painted(&h, "was made for /games/old") || shows(&h, "was made for /games/old"),
        "the Engine step says the Instance was made for another folder"
    );
}

/// The Profile step, walked to the end with `choose` pressed first; the commands it ran.
/// The first line of the Mods step of a Mod list.
/// The menu of the account row, which a saved key shows.
const KEY_MENU: &str = crate::pages::parts::nexus_row::MENU_TITLE;
const MODS_HEAD: &str = "Install 1 mod";

fn profile_walk(exec: &Arc<Script>, choose: Option<&str>) -> (Vec<Vec<String>>, String) {
    let mut h = harness(made(Step::Profile), exec);
    h.run_steps(4);
    settle(&mut h);
    if let Some(card) = choose {
        h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
            .click();
        settle(&mut h);
    }
    press(&mut h, NEXT);
    // The Beautiful card goes on to its Mods step: the list is installed there.
    if h.query_by_label_contains(MODS_HEAD).is_some() {
        h.query_by_label_contains("Install 1 mod")
            .expect("the Install button of the Mods step")
            .click();
        settle(&mut h);
        press(&mut h, NEXT);
    }
    let name = h.state().profiles().active().name.clone();
    (calls(exec), name)
}

fn list_runs(calls: &[Vec<String>]) -> Vec<&Vec<String>> {
    calls
        .iter()
        .filter(|c| c[0] == "modlist" && !is_read(c))
        .collect()
}

/// The reads of a list (its text and its plan), which put nothing in.
fn is_read(c: &[String]) -> bool {
    matches!(c.get(1).map(String::as_str), Some("show" | "plan"))
}

#[test]
fn a_first_run_puts_the_list_into_the_one_profile_and_names_it() {
    let exec = Arc::new(Script::default());
    let (calls, name) = profile_walk(&exec, None);
    let runs = list_runs(&calls);
    let (preview, install): (Vec<&Vec<String>>, Vec<&Vec<String>>) = runs
        .iter()
        .partition(|c| c.contains(&"--dry-run".to_owned()));
    assert!(!preview.is_empty() && install.len() == 1, "{runs:?}");
    // The preview of the choice reads the profile the Instance had; the install, after the wizard named the
    // profile, goes into the name it has now.
    for c in &preview {
        assert!(
            c.windows(2).any(|w| w == ["--profile", "Default"])
                || c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
            "{c:?}"
        );
    }
    for c in &install {
        assert!(
            c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
            "the install names the profile the wizard named: {c:?}"
        );
    }
    assert_eq!(name, "Beautiful");
}

#[test]
fn a_rerun_on_a_profile_with_mods_keeps_its_mods_and_its_name() {
    let exec = Arc::new(Script {
        mods: 3,
        ..Script::default()
    });
    let mut h = harness(made(Step::Profile), &exec);
    h.run_steps(4);
    settle(&mut h);
    assert!(
        h.query_by_label_contains("keeps its").is_none(),
        "the demo's step has no note about what Next will do"
    );
    assert!(
        painted(&h, "Default · 3 mods on"),
        "the Keep card says what the profile holds"
    );
    press(&mut h, NEXT);
    let calls = calls(&exec);
    assert!(
        !calls
            .iter()
            .any(|c| c[0] == "modlist" && !is_read(c) && !c.contains(&"--dry-run".to_owned())),
        "no install ran: {calls:?}"
    );
    assert_eq!(h.state().profiles().active().name, "Default");
}

#[test]
fn choosing_the_list_on_a_profile_with_mods_installs_into_it_and_still_keeps_its_name() {
    let exec = Arc::new(Script {
        mods: 3,
        ..Script::default()
    });
    let (calls, name) = profile_walk(&exec, Some("Beautiful"));
    let installs: Vec<_> = list_runs(&calls)
        .into_iter()
        .filter(|c| !c.contains(&"--dry-run".to_owned()))
        .collect();
    assert_eq!(installs.len(), 1, "{calls:?}");
    assert!(
        installs[0]
            .windows(2)
            .any(|w| w == ["--profile", "Default"])
    );
    assert_eq!(name, "Default");
}

#[test]
fn with_several_profiles_the_list_goes_into_the_one_the_instance_resolved() {
    let exec = Arc::new(Script {
        profile: "Hardcore",
        ..Script::default()
    });
    let (calls, _) = profile_walk(&exec, None);
    let runs = list_runs(&calls);
    assert!(runs.len() >= 2, "{runs:?}");
    // The preview of the choice reads the profile the Instance resolved; once the wizard has named that profile,
    // the Mod list goes into the name it has now.
    assert!(
        runs[0].windows(2).any(|w| w == ["--profile", "Hardcore"]),
        "{:?}",
        runs[0]
    );
    for c in &runs[1..] {
        assert!(
            c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
            "{c:?}"
        );
    }
}

/// `raul ttw` that does not answer until the test lets it.
struct Gate {
    inner: Script,
    open: Mutex<bool>,
    opened: std::sync::Condvar,
}

impl Exec for Gate {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        if args[0] == "ttw" {
            let mut open = self.open.lock().unwrap();
            while !*open {
                open = self.opened.wait(open).unwrap();
            }
        }
        self.inner.run(args)
    }
}

#[test]
fn the_logo_leaves_setup_for_home_by_mouse_and_keyboard_and_a_running_job_is_not_lost() {
    let gate = Arc::new(Gate {
        inner: Script::default(),
        open: Mutex::new(false),
        opened: std::sync::Condvar::new(),
    });
    let mut app = App::fixture(
        Fixture::new("flow", Setup::with(ttw_state())),
        Jobs::new(gate.clone())
            .scripted(SCRIPTED)
            .with_nexus(no_nexus()),
    );
    app.shell_mut().picker = Picker::default();
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    h.get_by_label(TTW_ADD).click();
    h.run_steps(8);
    assert!(h.query_by_label(TTW_CANCEL).is_some(), "the install runs");
    // By mouse.
    h.get_by_label(msg::LEAVE_SETUP).click();
    h.run_steps(8);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    for _ in 0..20 {
        h.run_steps(2);
    }
    assert_eq!(
        h.state().view(),
        View::Page(PageId::Home),
        "Home does not send the player back into setup"
    );
    // The install finishes while Home shows; coming back, its result is there.
    *gate.open.lock().unwrap() = true;
    gate.opened.notify_all();
    assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
    h.state_mut().open(View::Flow(Flow::Setup));
    h.run_steps(8);
    assert!(shows(&h, ST_ADDED), "the TTW row says it is installed");
}

#[test]
fn the_logo_is_a_focusable_button_the_keyboard_can_press() {
    let exec = Arc::new(Script::default());
    let mut h = harness(configured("/s"), &exec);
    h.run_steps(4);
    let logo = h.get_by_label(msg::LEAVE_SETUP);
    assert!(!logo.accesskit_node().is_disabled());
    logo.focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(8);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
}

// ---- regression tests of this round ----

/// `raul` as [`Script`] answers it, but a command that starts with `held` does not answer until the test lets
/// it, `lod generate` runs until it is stopped, and `detect` and `config list` answer what the test gives.
#[derive(Default)]
struct Staged {
    inner: Script,
    held: &'static [&'static str],
    open: Mutex<bool>,
    opened: std::sync::Condvar,
    /// What `raul detect` finds, when the test says.
    detect: Option<&'static str>,
    /// The storage folder `raul config list` names, when the test says.
    storage: Option<String>,
}

/// The line a `raul lod generate` run opens its stream with, before it builds anything.
const LOD_STARTED: &str = r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"started","dry_run":false,"resume":false,"instance":"/s/instance","profile":"Default","tool":{"name":"lodwright","path":"/s/lodwright","sha256":"00","version":null}}"#;

/// What that stream goes on with when the run is stopped.
const LOD_STOPPED: &str = concat!(
    r#"{"schema_version":1,"contract":"raul-events","seq":2,"command":"lod","event":"result","result":{"schema_version":1,"contract":"raul-lod-result","status":"cancelled","up_to_date":false,"dry_run":false,"mod":null,"files":null,"worlds":[],"lodwright":null,"error":{"code":"cancelled","message":"the build was halted"}}}"#,
    "\n",
    r#"{"schema_version":1,"contract":"raul-events","seq":3,"command":"lod","event":"finished","status":"cancelled","exit_code":4,"code":"cancelled","message":"the build was halted","resumable":false,"changed":false}"#,
);

impl Staged {
    fn holding(held: &'static [&'static str]) -> Arc<Staged> {
        Arc::new(Staged {
            held,
            ..Staged::default()
        })
    }

    fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    fn record(&self, args: &[String]) {
        self.inner.calls.lock().unwrap().push(args.to_vec());
    }

    /// The values `config set <key>` was given, in order.
    fn saved(&self, key: &str) -> Vec<String> {
        self.inner
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| starts(c, &["config", "set", key]))
            .map(|c| c[3].clone())
            .collect()
    }
}

fn said(stdout: String, code: i64) -> Output {
    Output {
        code: Some(code),
        stdout,
        stderr: String::new(),
    }
}

impl Exec for Staged {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        if !self.held.is_empty() && starts(args, self.held) {
            let mut open = self.open.lock().unwrap();
            while !*open {
                open = self.opened.wait(open).unwrap();
            }
        }
        if let Some(found) = self.detect
            && starts(args, &["detect"])
            && !args.iter().any(|a| a == "--folder")
        {
            self.record(args);
            return Ok(said(found.to_owned(), 0));
        }
        if let Some(storage) = &self.storage
            && starts(args, &["config", "list"])
        {
            self.record(args);
            let list = serde_json::json!({
                "schema_version": 1,
                "contract": "raul-config",
                "file": "/c",
                "entries": [
                    {"key": "game.newvegas", "value": "/games/nv"},
                    {"key": "storage.root", "value": storage},
                ],
            });
            return Ok(said(list.to_string(), 0));
        }
        self.inner.run(args)
    }

    fn run_cancellable(
        &self,
        args: &[String],
        on_line: &mut dyn FnMut(&str),
        cancel: &raul_ui_service::CancelHandle,
    ) -> Result<Output, String> {
        if !starts(args, &["lod", "generate"]) {
            return self.run_streaming(args, on_line);
        }
        self.record(args);
        // The job table learns of the job, and that it can be cancelled, from this line.
        on_line(LOD_STARTED);
        let start = std::time::Instant::now();
        while !cancel.is_requested() {
            if start.elapsed() > Duration::from_secs(30) {
                return Err("nobody stopped the build".to_owned());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        for line in LOD_STOPPED.lines() {
            on_line(line);
        }
        Ok(said(format!("{LOD_STARTED}\n{LOD_STOPPED}"), 4))
    }
}

/// A window on `state` that does not wait for its jobs, so a test acts while one is held.
fn window(
    state: State,
    exec: Arc<Staged>,
    picker: Picker,
    nexus: raul_ui_service::nexus::NexusDeps,
) -> Harness<'static, App> {
    let mut app = App::fixture(
        Fixture::new("flow", Setup::with(state)),
        Jobs::new(exec)
            .scripted(SCRIPTED)
            .scripted(&["lod-generate"])
            .with_nexus(nexus),
    );
    app.shell_mut().picker = picker;
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    h
}

fn cancelling_picker() -> Picker {
    Picker::with(Arc::new(Answers::new(Reply::Cancelled)))
}

fn picking(path: &str) -> Picker {
    Picker::with(Arc::new(Answers::new(Reply::Chosen(path.into()))))
}

/// Runs frames until `ready`; what it waits for comes from threads of its own.
fn wait_until(
    h: &mut Harness<'static, App>,
    what: &str,
    mut ready: impl FnMut(&Harness<'static, App>) -> bool,
) {
    let start = std::time::Instant::now();
    loop {
        h.step();
        if ready(h) {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "never happened: {what}; the window says {:?}",
            h.query_all_by_label_contains("")
                .filter_map(|n| n
                    .accesskit_node()
                    .label()
                    .or_else(|| n.accesskit_node().value()))
                .collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn shows(h: &Harness<'static, App>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some() || painted(h, text)
}

fn wait_for_label(h: &mut Harness<'static, App>, text: &str) {
    wait_until(h, text, |h| shows(h, text));
}

fn enabled(h: &Harness<'static, App>, label: &str) -> bool {
    h.query_all_by_label(label)
        .next()
        .is_some_and(|n| !n.accesskit_node().is_disabled())
}

/// Presses the `nth` node called `label`, without waiting for any job.
fn click_nth(h: &mut Harness<'static, App>, label: &str, nth: usize) {
    h.run_steps(2);
    scroll_nth(h, label, nth);
    h.get_all_by_label(label).nth(nth).unwrap().click();
    h.run_steps(2);
}

/// [`browse`] on the `nth` Browse of the step, without waiting for any job.
fn browse_nth(h: &mut Harness<'static, App>, nth: usize) {
    click_nth(h, BROWSE, nth);
    click_nth(h, OTHER_FOLDER, 0);
    crate::picker::fake::until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    wait_for_label(h, USE_FOLDER);
    click_nth(h, USE_FOLDER, 0);
}

/// B51: a path the configuration refused is said on the Storage step, under its row.
#[test]
fn a_refused_storage_path_is_said_under_the_row() {
    let why = "/mnt/full is not a folder Toolbox can use";
    let state = State {
        storage: Field::typed(
            Key::StorageRoot,
            Some("/s"),
            "/mnt/full",
            Save::Refused(why.into()),
        ),
        space: Fetch::Ready(150 * GB),
        ..made(Step::Storage)
    };
    let exec = Arc::new(Script::default());
    let h = harness(state, &exec);
    assert!(painted(&h, why), "the refusal is said under the field");
    assert!(
        h.query_all_by_label(why).next().is_some(),
        "and it is the field's own status"
    );
}

/// B52: a far-view build that was stopped shows no failure; the step is undecided again.
#[test]
fn a_stopped_far_view_shows_no_failure_and_offers_the_choice_again() {
    let state = State {
        starting: Starting::Empty,
        ..made(Step::Lod)
    };
    let exec = Arc::new(Staged::default());
    let mut h = window(state, exec, cancelling_picker(), no_nexus());
    wait_until(&mut h, BUILD_NOW, |h| enabled(h, BUILD_NOW));
    click_nth(&mut h, BUILD_NOW, 0);
    wait_until(&mut h, STOP, |h| enabled(h, STOP));
    assert!(!enabled(&h, NEXT), "Next waits for the build");
    click_nth(&mut h, STOP, 0);
    wait_until(&mut h, "the choice again", |h| enabled(h, BUILD_NOW));
    for failure in [LOD_FAILED.what, LOD_NOT_BUILT] {
        assert!(!shows(&h, failure), "no failure is shown: {failure}");
    }
    assert!(
        next_stays(&mut h, LOD_HERO_HEAD),
        "the far view is undecided: Next does not go on"
    );
    click_nth(&mut h, LATER, 0);
    assert!(shows(&h, ROW_DONE_GAME), "Later lets the step be left");
}

/// B63: while a find runs, Find does not start a second one; the demo's Find shows it works instead of going off.
#[test]
fn a_find_that_runs_is_not_started_again() {
    let state = State {
        step: Step::Game,
        ..configured("/s")
    };
    let exec = Staged::holding(&["detect"]);
    let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
    click_nth(&mut h, FIND, 0);
    assert!(shows(&h, ST_LOOKING), "the folder says it looks");
    click_nth(&mut h, FIND, 0);
    assert!(!shows(&h, FIND_WAITING));
    exec.release();
    wait_until(&mut h, "the find ended", |h| !shows(h, ST_LOOKING));
    let finds = exec
        .inner
        .calls
        .lock()
        .unwrap()
        .clone()
        .iter()
        .filter(|c| c[0] == "detect" && !c.contains(&"--folder".to_owned()))
        .count();
    assert_eq!(finds, 1, "one search ran");
}

/// B63: a Find that a running TTW install would lock is not offered while the install runs.
#[test]
fn a_find_is_not_offered_while_the_ttw_install_runs() {
    let state = State {
        ttw_run: TtwRun::Installing(Some(40), "Building archives".into()),
        ..ttw_state()
    };
    let exec = Arc::new(Staged::default());
    let h = window(state, exec, cancelling_picker(), no_nexus());
    assert_eq!(
        h.query_all_by_label(FIND).count(),
        0,
        "no row looks for anything while the install runs"
    );
    assert!(!shows(&h, FIND_WAITING));
}

/// B64: Next waits while the game is looked for, and goes on once the search ends.
#[test]
fn next_waits_while_the_game_is_looked_for() {
    let state = State {
        step: Step::Game,
        ..configured("/s")
    };
    let exec = Staged::holding(&["detect"]);
    let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
    click_nth(&mut h, FIND, 0);
    assert!(shows(&h, ST_LOOKING));
    assert!(
        next_stays(&mut h, LABEL_GAME_FIND),
        "Next waits while Looking"
    );
    exec.release();
    wait_until(&mut h, "the search ended", |h| !shows(h, ST_LOOKING));
    click_nth(&mut h, NEXT, 0);
    wait_for_label(&mut h, LABEL_STORAGE_FIND);
}

/// B64: a Fallout 3 folder found after the TTW step was left is still filled in and saved.
#[test]
fn a_find_that_ends_after_its_step_was_left_is_saved() {
    let exec = Arc::new(Staged {
        held: &["detect"],
        detect: Some(r#"[{"game":"fallout3","path":"/games/fo3"}]"#),
        ..Staged::default()
    });
    let state = State {
        space: Fetch::Ready(150 * GB),
        ..made(Step::Ttw)
    };
    let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
    click_nth(&mut h, FIND, 0);
    click_nth(&mut h, TTW_SKIP, 0);
    wait_for_label(&mut h, TITLE_PROFILE);
    assert_eq!(exec.saved("game.fallout3"), Vec::<String>::new());
    exec.release();
    wait_until(&mut h, "the found folder is saved", |_| {
        exec.saved("game.fallout3") == ["/games/fo3"]
    });
}

/// The TTW step with a synthetic installer file in the Downloads folder of `home`; the file's path.
fn ttw_with_a_package(
    home: &Path,
    held: &'static [&'static str],
) -> (Harness<'static, App>, Arc<Staged>, String) {
    let downloads = home.join("Downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    let mut bytes = vec![0_u8; 1_000_000];
    bytes[..4].copy_from_slice(b"BSA\0");
    let package = downloads.join("Example 3.4.0.mpi");
    std::fs::write(&package, bytes).unwrap();
    let exec = Staged::holding(held);
    let state = State {
        space: Fetch::Ready(150 * GB),
        ..made(Step::Ttw)
    };
    let mut h = window(state, exec.clone(), picking("/games/fo3-new"), no_nexus());
    h.state_mut().shell_mut().home = Some(home.to_path_buf());
    (h, exec, package.to_string_lossy().into_owned())
}

/// D7: the installer file a search found is saved, not only shown.
#[test]
fn the_installer_file_a_search_found_is_saved() {
    let home = nvmod_testkit::TempDir::new("gui-setup-package");
    let (mut h, exec, package) = ttw_with_a_package(home.path(), &[]);
    click_nth(&mut h, FIND, 1);
    wait_until(&mut h, "the package is saved", |_| {
        exec.saved("ttw.package") == [package.clone()]
    });
}

/// D7 and D8: a file found while another path is being saved waits its turn and is saved too.
#[test]
fn an_installer_file_found_during_another_save_is_saved_after_it() {
    let home = nvmod_testkit::TempDir::new("gui-setup-package-queued");
    let (mut h, exec, package) =
        ttw_with_a_package(home.path(), &["config", "set", "game.fallout3"]);
    browse_nth(&mut h, 0);
    click_nth(&mut h, FIND, 1);
    wait_for_label(&mut h, &package);
    exec.release();
    wait_until(&mut h, "the package is saved", |_| {
        exec.saved("ttw.package") == [package.clone()]
    });
    assert_eq!(exec.saved("game.fallout3"), ["/games/fo3-new"]);
}

/// D8 and D2: a folder picked while the one before is being saved is saved after it, and the row says Saving
/// meanwhile.
#[test]
fn a_folder_picked_during_a_save_is_saved_after_it() {
    let state = State {
        step: Step::Game,
        ..State::opened(Config::with("/c", &[]), None)
    };
    let exec = Staged::holding(&["config", "set"]);
    let mut h = window(state, exec.clone(), picking("/games/new"), no_nexus());
    browse_nth(&mut h, 0);
    assert!(shows(&h, ST_SAVING), "the row says Saving");
    h.state_mut().shell_mut().picker = picking("/games/newer");
    browse_nth(&mut h, 0);
    assert!(shows(&h, ST_SAVING), "the row still says Saving");
    assert!(!shows(&h, ST_NOT_CHECKED));
    exec.release();
    wait_until(&mut h, "both picks are saved", |_| {
        exec.saved("game.newvegas") == ["/games/new", "/games/newer"]
    });
    wait_for_label(&mut h, "All DLC found");
    assert_eq!(
        field_value(&h, LABEL_GAME).as_deref(),
        Some("/games/newer"),
        "the last pick is the one shown"
    );
}

/// D2: a Storage folder that waits behind another save says Saving too.
#[test]
fn a_storage_folder_that_waits_its_turn_says_saving() {
    let mut state = made(Step::Storage);
    state.game.save = Save::Saving;
    let exec = Arc::new(Staged::default());
    let mut h = window(state, exec, picking("/mnt/mods"), no_nexus());
    browse_nth(&mut h, 0);
    assert!(shows(&h, ST_SAVING));
}

/// A keyring that can be made to break or to hold its answer.
#[derive(Default)]
struct Ring {
    broken: std::sync::atomic::AtomicBool,
    held: Mutex<bool>,
    released: std::sync::Condvar,
}

impl raul_core::nexus::KeyStore for Ring {
    fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
        let mut held = self.held.lock().unwrap();
        while *held {
            held = self.released.wait(held).unwrap();
        }
        drop(held);
        assert!(
            !self.broken.load(std::sync::atomic::Ordering::SeqCst),
            "the keyring broke, as the test asked"
        );
        Ok(None)
    }
    fn set(&self, _: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
        Ok(())
    }
    fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
        Ok(())
    }
}

fn ringed(ring: &Arc<Ring>) -> raul_ui_service::nexus::NexusDeps {
    raul_ui_service::nexus::NexusDeps {
        keyring: ring.clone(),
        ..no_nexus()
    }
}

/// B58: a status read that failed shows why, and the key is read again when the step is entered again.
#[test]
fn a_failed_key_status_is_said_and_read_again_on_reentry() {
    const WHY: &str = "the job stopped unexpectedly";
    let ring = Arc::new(Ring::default());
    ring.broken.store(true, std::sync::atomic::Ordering::SeqCst);
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(listed(), &exec, cancelling_picker(), ringed(&ring));
    h.get_by_label(crate::ui::notice::DETAILS).click();
    h.run_steps(4);
    assert!(says(&h, WHY), "the key row says why");
    ring.broken
        .store(false, std::sync::atomic::Ordering::SeqCst);
    press(&mut h, BACK);
    press(&mut h, NEXT);
    assert!(shows(&h, "Nexus Mods"), "back on the Mods step");
    assert!(!shows(&h, WHY), "the key was read again");
}

/// B59: while the status is read, Save is off even with a key typed: where it would be kept is not known.
#[test]
fn save_is_off_while_the_key_status_is_read() {
    let ring = Arc::new(Ring::default());
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(listed(), &exec, cancelling_picker(), ringed(&ring));
    let role = eframe::egui::accesskit::Role::PasswordInput;
    h.get_by_role(role).click();
    h.run_steps(2);
    h.get_by_role(role).type_text("typed-test-key-123456");
    h.run_steps(2);
    assert!(enabled(&h, NEXUS_SAVE), "a typed key can be saved");
    press(&mut h, BACK);
    *ring.held.lock().unwrap() = true;
    click_nth(&mut h, NEXT, 0);
    wait_for_label(&mut h, crate::pages::parts::nexus_row::READING);
    assert!(!enabled(&h, NEXUS_SAVE), "Save waits for the status");
    *ring.held.lock().unwrap() = false;
    ring.released.notify_all();
    wait_until(&mut h, "Save is on again", |h| enabled(h, NEXUS_SAVE));
}

/// Saves a key the way the Settings page's job does: into the keyring.
fn save_elsewhere(nexus: &raul_ui_service::nexus::NexusDeps) {
    nexus
        .keyring
        .set(&raul_core::nexus::Secret::new("saved-key-123456").unwrap())
        .unwrap();
}

/// D1: a key saved in Settings while the wizard was away shows when it is opened again.
#[test]
fn a_key_saved_in_settings_reaches_the_wizard() {
    let storage = nvmod_testkit::TempDir::new("gui-setup-settings-key");
    let instance = storage.path().join("instance");
    std::fs::create_dir_all(&instance).unwrap();
    std::fs::write(
        instance.join("nvmod-instance.json"),
        r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
    )
    .unwrap();
    let folder = storage.path().to_string_lossy().into_owned();
    let exec = Arc::new(Staged {
        storage: Some(folder.clone()),
        ..Staged::default()
    });
    let state = State {
        instance_step: InstanceStep::Made,
        step: Step::Mods,
        ..configured(&folder)
    };
    let nexus = keyed_nexus(None);
    let mut h = window(state, exec, cancelling_picker(), nexus.clone());
    settle(&mut h);
    assert!(!shows(&h, KEY_MENU), "no key yet");
    press(&mut h, msg::LEAVE_SETUP);
    save_elsewhere(&nexus);
    h.state_mut().open(View::Flow(Flow::Setup));
    settle(&mut h);
    assert!(shows(&h, KEY_MENU), "the saved key shows");
}

/// D1: the same when a job that still runs keeps the wizard from starting over.
#[test]
fn a_key_saved_in_settings_reaches_a_wizard_that_is_busy() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_install: Fetch::Loading,
        ..made(Step::Mods)
    };
    let nexus = keyed_nexus(None);
    let mut h = harness_nexus(state, &exec, cancelling_picker(), nexus.clone());
    assert!(!shows(&h, KEY_MENU), "no key yet");
    press(&mut h, msg::LEAVE_SETUP);
    save_elsewhere(&nexus);
    h.state_mut().open(View::Flow(Flow::Setup));
    settle(&mut h);
    assert!(shows(&h, KEY_MENU), "the saved key shows");
}

/// D1: Run setup again starts the key's row over: a Replace that was open is closed.
#[test]
fn run_setup_again_resets_the_key_row() {
    let exec = Arc::new(Script::default());
    let mut h = harness_nexus(
        listed(),
        &exec,
        cancelling_picker(),
        keyed_nexus(Some("saved-test-key-123456")),
    );
    let field = eframe::egui::accesskit::Role::PasswordInput;
    nexus_menu(&mut h, crate::pages::parts::nexus_row::REPLACE_KEY);
    assert!(h.query_by_role(field).is_some(), "Replace shows the field");
    h.state_mut().shell_mut().restart_setup = true;
    settle(&mut h);
    for label in [START, NEXT, NEXT, SET_UP_ENGINE, NEXT, TTW_SKIP, NEXT] {
        press(&mut h, label);
    }
    assert!(shows(&h, "Nexus Mods"), "on the Mods step again");
    assert!(h.query_by_role(field).is_none(), "the mask is back");
    assert!(shows(&h, KEY_MENU));
}

/// B56: a version read that failed is said under the row, and the read is asked again the next time the step
/// opens. `raul detect --folder` answers nothing readable, so the read fails.
#[test]
fn a_failed_version_read_is_said_and_asked_again() {
    struct NoInfo(Arc<Script>);
    impl Exec for NoInfo {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.first().map(String::as_str) == Some("detect")
                && args.iter().any(|a| a == "--folder")
            {
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "the version could not be read\n".into(),
                });
            }
            self.0.run(args)
        }
    }
    let exec = Arc::new(NoInfo(Arc::new(Script::default())));
    let state = State {
        step: Step::Game,
        ..configured("/s")
    };
    let app = App::fixture(
        Fixture::new("flow", Setup::with(state)),
        Jobs::new(exec.clone())
            .scripted(SCRIPTED)
            .with_nexus(no_nexus()),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    settle(&mut h);
    // Leave the step and come back: the read is asked again, and it fails again, so the error is said.
    press(&mut h, BACK);
    press(&mut h, START);
    assert!(
        says(&h, INFO_FAILED),
        "the row says the version could not be read"
    );
}

/// D5: a name that is too long says what is wrong with it, not that it is taken. The name dialog has no words
/// for a too-long name (the demo's name field takes no more than `NAME_MAX` characters), so the step says it.
#[test]
fn a_name_that_is_too_long_says_so() {
    assert!(
        PROFILE_TOO_LONG.contains("too long"),
        "the error of a too-long name says the name is too long"
    );
    assert_eq!(
        PROFILE_TOO_LONG.replace("{n}", &NAME_MAX.to_string()),
        "The name is too long. A profile name holds up to 40 characters."
    );
    // What the person sees on the Profile step with such a name.
    let state = State {
        starting: Starting::Empty,
        profile: "x".repeat(NAME_MAX + 1),
        existing: Fetch::Ready(Existing {
            profile: "Default".to_owned(),
            mods: 0,
        }),
        ..made(Step::Profile)
    };
    let exec = Arc::new(Script::default());
    let h = harness(state, &exec);
    assert!(
        h.query_by_label("The name is too long. A profile name holds up to 40 characters.")
            .is_some(),
        "the step says the name is too long"
    );
    let taken = NameError::Duplicate.text(Named::Profile).unwrap();
    assert!(!shows(&h, taken), "a long name is not said to be taken");
    let mut h = h;
    assert!(
        next_stays(&mut h, LABEL_PROFILES),
        "Next waits for a name that fits"
    );
}

/// Run setup again while the list is put in keeps the install: the Mods step still says it runs and offers
/// Cancel, no second one starts, and what it answers is taken.
#[test]
fn run_setup_again_keeps_the_list_install_that_runs() {
    let storage = nvmod_testkit::TempDir::new("gui-setup-restart-install");
    let instance = storage.path().join("instance");
    std::fs::create_dir_all(&instance).unwrap();
    std::fs::write(
        instance.join("nvmod-instance.json"),
        r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
    )
    .unwrap();
    let exec = Arc::new(Staged {
        held: &["modlist", "fill"],
        storage: Some(storage.path().to_string_lossy().into_owned()),
        ..Staged::default()
    });
    let mut h = window(listed(), exec.clone(), cancelling_picker(), no_nexus());
    wait_until(&mut h, INSTALL_ONE, |h| enabled(h, INSTALL_ONE));
    click_nth(&mut h, INSTALL_ONE, 0);
    wait_for_label(&mut h, MODS_INSTALLING);

    h.state_mut().shell_mut().restart_setup = true;
    h.run_steps(2);
    for label in [START, NEXT, NEXT, NEXT, TTW_SKIP] {
        wait_until(&mut h, label, |h| enabled(h, label));
        click_nth(&mut h, label, 0);
    }
    wait_until(&mut h, "the Beautiful list is read", |h| {
        shows(h, "ready in your downloads") && enabled(h, NEXT)
    });
    click_nth(&mut h, NEXT, 0);

    wait_for_label(&mut h, MODS_INSTALLING);
    assert!(enabled(&h, MODS_CANCEL), "the install can still be stopped");
    h.run_steps(2);
    h.get_by_label(BACK).click();
    h.run_steps(4);
    assert!(shows(&h, MODS_CANCEL), "Back waits for the install");
    assert!(!enabled(&h, INSTALL_ONE), "no second install is offered");
    exec.release();
    wait_until(&mut h, "the install's answer is taken", |h| {
        !shows(h, MODS_INSTALLING) && h.query_all_by_label(MODS_INSTALL_NONE).next().is_some()
    });
    let fills = calls_of(&exec.inner)
        .iter()
        .filter(|c| starts(c, &["modlist", "fill"]))
        .count();
    assert_eq!(fills, 1, "the list was put in once");
}

/// Leaving the wizard and opening it again keeps the list install that runs.
#[test]
fn opening_the_wizard_again_keeps_the_list_install_that_runs() {
    let (mut h, exec) = installing();
    click_nth(&mut h, msg::LEAVE_SETUP, 0);
    h.state_mut().open(View::Flow(Flow::Setup));
    h.run_steps(4);
    assert!(shows(&h, MODS_INSTALLING), "the install is still shown");
    assert!(enabled(&h, MODS_CANCEL), "and can be stopped");
    assert!(!enabled(&h, INSTALL_ONE), "no second install is offered");
    exec.release();
}

/// The Done step does not say Found for a space that is still being read.
#[test]
fn done_says_the_space_is_being_read_while_it_is() {
    let state = State {
        step: Step::Done,
        ttw: Choice::Chosen,
        far: Far::Built,
        space: Fetch::Loading,
        ..configured("/s")
    };
    let exec = Arc::new(Script::default());
    let h = harness(state, &exec);
    assert!(shows(&h, ST_READING), "the storage row says it is reading");
    assert_eq!(
        h.query_all_by_label_contains(ST_FOUND).count(),
        1,
        "only the game row says Found"
    );
}

/// The state line counts the steps; Welcome has no count.
#[test]
fn the_state_line_counts_the_steps_and_welcome_has_none() {
    let mut page = Setup::with(made(Step::Game));
    assert!(page.state_line().contains(" of "), "{}", page.state_line());
    page.state.step = Step::Welcome;
    assert_eq!(page.state_line(), String::new(), "Welcome has no count");
}

/// B54: a search whose thread is gone without an answer is not waited for — the channel is disconnected, so it
/// says nothing was found and `Looking…` ends instead of holding the step forever.
#[test]
fn a_package_search_that_loses_its_thread_ends_as_not_found() {
    let (tx, rx) = std::sync::mpsc::channel::<Option<PathBuf>>();
    assert!(
        matches!(package_answer(&rx), PackageAnswer::Waiting),
        "an answer that is not there yet is waited for"
    );
    drop(tx);
    assert!(
        matches!(package_answer(&rx), PackageAnswer::NotFound),
        "a search whose channel is gone found nothing"
    );
    let (tx, rx) = std::sync::mpsc::channel::<Option<PathBuf>>();
    let found = PathBuf::from("/users/player/Downloads/TTW_3.4.7z");
    tx.send(Some(found.clone())).unwrap();
    assert_eq!(
        package_answer(&rx),
        PackageAnswer::Found(found),
        "the file is taken"
    );
}

/// The `raul lod settings …` calls the script has recorded so far.
fn settings_calls(exec: &Arc<Script>) -> usize {
    calls(exec)
        .iter()
        .filter(|c| c.get(1).map(String::as_str) == Some("settings"))
        .count()
}

/// B50: a quality read that failed is said where the choice would be, and the read is asked again when the
/// step opens again — not on every frame while the step is shown.
#[test]
fn a_failed_quality_read_is_said_and_read_again_when_the_step_reopens() {
    let exec = Arc::new(Script::default());
    // `raul lod settings show` answers nothing readable, so the read of the quality fails. The Profile is the
    // Empty one: it has no Mods step, so the LOD step never waits for Mods and always shows the quality.
    let empty = State {
        starting: Starting::Empty,
        profile: FIRST_PROFILE.into(),
        ..made(Step::Lod)
    };
    let mut h = harness(empty, &exec);
    assert!(
        h.query_by_label_contains(QUALITY_READ_FAILED).is_some(),
        "the step says the quality could not be read"
    );
    let after_first = settings_calls(&exec);
    // Leave the step and come back: Back goes to the Profile step, Next opens the LOD step, which reads again.
    press(&mut h, BACK);
    assert!(
        h.query_by_label_contains(QUALITY_READ_FAILED).is_none(),
        "the LOD step was left"
    );
    press(&mut h, NEXT);
    let after_reentry = settings_calls(&exec);
    assert!(
        after_reentry > after_first,
        "the read was asked again when the step opened: {:?}",
        calls(&exec)
    );
    h.run_steps(10);
    assert_eq!(
        settings_calls(&exec),
        after_reentry,
        "the read is not asked on every frame"
    );
    assert!(h.query_by_label_contains(QUALITY_READ_FAILED).is_some());
}

/// B55: while the list is being put in, the step has Cancel, and Back and Next wait.
#[test]
fn the_mods_step_can_be_stopped_while_its_install_runs() {
    let exec = Arc::new(Script::default());
    let state = State {
        list_install: Fetch::Loading,
        ..made(Step::Mods)
    };
    let mut h = harness(state, &exec);
    assert!(
        h.query_by_label(MODS_CANCEL).is_some(),
        "the install can be stopped"
    );
    scroll_to(&mut h, BACK);
    h.get_by_label(BACK).click();
    h.run_steps(4);
    assert!(shows(&h, MODS_CANCEL), "Back waits");
    scroll_to(&mut h, NEXT);
    assert!(
        h.get_by_label(NEXT).accesskit_node().is_disabled(),
        "Next waits"
    );
}

/// B57: a free-space read that failed is read again when the Storage step shows, and Done does not say Found
/// for a space it never read.
#[test]
fn a_failed_space_read_is_read_again_and_done_does_not_say_found() {
    let exec = Arc::new(Script::default());
    let state = State {
        step: Step::Engine,
        space: Fetch::Failed("the folder could not be read".into()),
        ..configured("/s")
    };
    let mut h = harness(state, &exec);
    assert!(
        !calls(&exec).iter().any(|c| c[0] == "space"),
        "nothing read the space yet: {:?}",
        calls(&exec)
    );
    press(&mut h, BACK);
    assert!(
        calls(&exec).iter().any(|c| c[0] == "space"),
        "the Storage step read the space again: {:?}",
        calls(&exec)
    );

    let exec = Arc::new(Script::default());
    let done = State {
        step: Step::Done,
        ttw: Choice::Chosen,
        far: Far::Built,
        space: Fetch::Failed("the folder could not be read".into()),
        ..configured("/s")
    };
    let mut h = harness(done, &exec);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains(ST_FREE_UNKNOWN).is_some(),
        "the storage row does not say Found"
    );
}

/// D3: with nothing ready to install, Install is off and says why on hover.
#[test]
fn the_install_button_says_why_when_nothing_is_ready_to_install() {
    let state = State {
        list_plan: Fetch::Ready(beautiful_plan()),
        ..made(Step::Mods)
    };
    let exec = Arc::new(Script::default());
    let mut h = harness(state, &exec);
    h.run_steps(4);
    let install = || (egui::accesskit::Role::Button, MODS_INSTALL_NONE);
    assert!(
        h.get_by_role_and_label(install().0, install().1)
            .accesskit_node()
            .is_disabled(),
        "Install is off while nothing is ready"
    );
    h.get_by_role_and_label(install().0, install().1).hover();
    wait_for_label(&mut h, "No downloaded files to install yet");
}

/// D3: a list with TTW in it is not installed before TTW is, and Install says so on hover.
#[test]
fn the_install_button_waits_for_ttw_and_says_so() {
    let exec = Arc::new(Script {
        list_needs_ttw: true,
        ..Script::default()
    });
    let mut h = harness(listed(), &exec);
    let install = "Install 1 mods…";
    assert!(!enabled(&h, install), "TTW is not installed");
    h.get_by_label(install).hover();
    wait_for_label(&mut h, "Install TTW first");

    let state = State {
        ttw: Choice::Chosen,
        ..listed()
    };
    let h = harness(state, &exec);
    assert!(enabled(&h, install), "with TTW the list can be installed");
}

/// D9: Install TTW is off while a path the configuration refused is on the step.
#[test]
fn install_ttw_waits_while_a_path_the_config_refused_is_on_the_step() {
    let mut state = ttw_state();
    state.ttw_package.save =
        Save::Refused("/users/player/Downloads is not a folder TTW can use".into());
    let exec = Arc::new(Script::default());
    let mut h = harness(state, &exec);
    h.run_steps(4);
    assert!(
        h.get_by_label(TTW_ADD).accesskit_node().is_disabled(),
        "Install TTW is off while the save was refused"
    );
}

/// The threads of the disks' scans, held until the test runs them, or refused.
#[derive(Default)]
struct Scans {
    held: Mutex<Vec<ScanJob>>,
    started: std::sync::atomic::AtomicUsize,
    refuse: std::sync::atomic::AtomicBool,
}

impl Scans {
    fn threads(self: &Arc<Self>) -> Threads {
        let scans = Arc::clone(self);
        Threads(Arc::new(move |job: ScanJob| {
            if scans.refuse.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(std::io::Error::other("no thread, as the test asked"));
            }
            scans
                .started
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            scans.held.lock().unwrap().push(job);
            Ok(())
        }))
    }

    fn refusing(&self, refuse: bool) {
        self.refuse
            .store(refuse, std::sync::atomic::Ordering::SeqCst);
    }

    fn started(&self) -> usize {
        self.started.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn run(&self) {
        let held = std::mem::take(&mut *self.held.lock().unwrap());
        for job in held {
            job();
        }
    }
}

/// A window of `size` on `page` with the jobs `jobs` and a dialog that is cancelled.
fn page_window(page: Setup, jobs: Jobs, size: [f32; 2]) -> Harness<'static, App> {
    let mut app = App::fixture(
        Fixture::new("flow", page),
        jobs.scripted(SCRIPTED).with_nexus(no_nexus()),
    );
    app.shell_mut().picker = cancelling_picker();
    let mut h = Harness::builder().with_size(size).build_eframe(|cc| {
        crate::set_up(&cc.egui_ctx);
        app
    });
    settle(&mut h);
    h
}

fn escape(h: &mut Harness<'static, App>) {
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
}

/// The Game step on a machine whose home, a synthetic one, holds a game copy.
fn game_step_with_a_copy(home: &Path, scans: &Arc<Scans>) -> Harness<'static, App> {
    let game = home.join("Games/Fallout New Vegas");
    std::fs::create_dir_all(&game).unwrap();
    nvmod_testkit::BaseBuilder::steam().write(&game);
    let mut page = Setup::with(made(Step::Game));
    page.disks.threads = scans.threads();
    let context = raul_core::context::Context::new()
        .with_search_home(home.to_path_buf())
        .without_run_log();
    let jobs = Jobs::new(Arc::new(Script::default())).with_context(context);
    page_window(page, jobs, [1280.0, 800.0])
}

/// B61: Browse opens at once with a loading row while the disks are scanned off the UI thread, the rows come
/// when the scan ends, and the disks are scanned once per session.
#[test]
fn browse_shows_a_loading_row_while_the_disks_are_scanned_once() {
    let home = nvmod_testkit::TempDir::new("gui-setup-scan");
    let scans = Arc::new(Scans::default());
    let mut h = game_step_with_a_copy(home.path(), &scans);
    click_nth(&mut h, BROWSE, 0);
    assert!(shows(&h, PICK_GAME), "the picker is open");
    assert!(shows(&h, LOOKING_IN), "with its loading row");
    assert!(!row_shown(&h, COPY_ROW), "nothing was found yet");
    assert_eq!(scans.started(), 1);
    escape(&mut h);
    click_nth(&mut h, BROWSE, 0);
    assert!(shows(&h, LOOKING_IN), "the same scan still runs");
    assert_eq!(scans.started(), 1);
    scans.run();
    wait_until(&mut h, COPY_ROW, |h| row_shown(h, COPY_ROW));
    assert!(!shows(&h, LOOKING_IN), "the loading row is gone");
    assert!(shows(&h, PICK_GAME), "the picker stays open");
    escape(&mut h);
    assert!(!shows(&h, PICK_GAME), "and one Escape closes it");
    click_nth(&mut h, BROWSE, 0);
    assert!(row_shown(&h, COPY_ROW));
    assert_eq!(scans.started(), 1, "once per session");
}

/// B61: a scan whose thread cannot be started is started again by the next picker.
#[test]
fn a_scan_that_cannot_start_is_tried_again_by_the_next_picker() {
    let home = nvmod_testkit::TempDir::new("gui-setup-scan-refused");
    let scans = Arc::new(Scans::default());
    scans.refusing(true);
    let mut h = game_step_with_a_copy(home.path(), &scans);
    click_nth(&mut h, BROWSE, 0);
    assert!(shows(&h, PICK_GAME));
    assert!(!shows(&h, LOOKING_IN), "nothing is being looked for");
    escape(&mut h);
    scans.refusing(false);
    click_nth(&mut h, BROWSE, 0);
    assert_eq!(scans.started(), 1, "tried again");
    scans.run();
    wait_until(&mut h, COPY_ROW, |h| row_shown(h, COPY_ROW));
}

/// B60: the TTW step looks for the installer file once per session, also when the wizard is left and opened
/// again, and a search that could not start is tried again.
#[test]
fn the_installer_file_is_searched_once_per_session() {
    let storage = nvmod_testkit::TempDir::new("gui-setup-scan-once");
    let instance = storage.path().join("instance");
    std::fs::create_dir_all(&instance).unwrap();
    std::fs::write(
        instance.join("nvmod-instance.json"),
        r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
    )
    .unwrap();
    let folder = storage.path().to_string_lossy().into_owned();
    let exec = Arc::new(Staged {
        storage: Some(folder.clone()),
        ..Staged::default()
    });
    let scans = Arc::new(Scans::default());
    scans.refusing(true);
    let mut page = Setup::with(State {
        instance_step: InstanceStep::Made,
        step: Step::Ttw,
        space: Fetch::Ready(150 * GB),
        ..configured(&folder)
    });
    page.disks.threads = scans.threads();
    let mut h = page_window(page, Jobs::new(exec), [1280.0, 800.0]);
    h.state_mut().shell_mut().home = Some(storage.path().to_path_buf());
    press(&mut h, BACK);
    press(&mut h, NEXT);
    assert!(shows(&h, TITLE_TTW));
    scans.refusing(false);
    press(&mut h, BACK);
    press(&mut h, NEXT);
    assert_eq!(
        scans.started(),
        1,
        "a search that did not start is tried again"
    );
    scans.run();
    settle(&mut h);
    press(&mut h, BACK);
    press(&mut h, NEXT);
    assert_eq!(scans.started(), 1, "not on every visit of the step");
    press(&mut h, msg::LEAVE_SETUP);
    h.state_mut().open(View::Flow(Flow::Setup));
    settle(&mut h);
    assert!(shows(&h, TITLE_TTW), "the wizard resumed on TTW");
    assert_eq!(scans.started(), 1, "nor when the wizard is opened again");
}

/// B60: the TTW picker lists the Downloads folder once; Find asks for another look.
#[test]
fn the_ttw_picker_lists_the_downloads_once_until_find_asks_again() {
    let home = nvmod_testkit::TempDir::new("gui-setup-downloads-once");
    let downloads = home.path().join("Downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    let (first, second) = (downloads.join("First.mpi"), downloads.join("Second.mpi"));
    std::fs::write(first, b"synthetic").unwrap();
    let state = State {
        space: Fetch::Ready(150 * GB),
        ..made(Step::Ttw)
    };
    let mut h = page_window(
        Setup::with(state),
        Jobs::new(Arc::new(Script::default())),
        [1280.0, 800.0],
    );
    h.state_mut().shell_mut().home = Some(home.path().to_path_buf());
    click_nth(&mut h, BROWSE, 1);
    assert!(shows(&h, "First.mpi"));
    escape(&mut h);
    std::fs::write(second, b"synthetic").unwrap();
    click_nth(&mut h, BROWSE, 1);
    assert!(shows(&h, "First.mpi"));
    assert!(!shows(&h, "Second.mpi"), "the folder is not read again");
    escape(&mut h);
    click_nth(&mut h, FIND, 1);
    wait_until(&mut h, "the search ends", |h| {
        enabled(h, BROWSE) && !shows(h, ST_LOOKING)
    });
    click_nth(&mut h, BROWSE, 1);
    assert!(shows(&h, "Second.mpi"), "Find asked for another look");
}

const INSTALL_ONE: &str = "Install 1 mods…";

/// The Mods step with its install running and held.
fn installing() -> (Harness<'static, App>, Arc<Staged>) {
    let exec = Staged::holding(&["modlist", "fill"]);
    let mut h = window(listed(), exec.clone(), cancelling_picker(), no_nexus());
    wait_until(&mut h, INSTALL_ONE, |h| enabled(h, INSTALL_ONE));
    click_nth(&mut h, INSTALL_ONE, 0);
    wait_for_label(&mut h, MODS_INSTALLING);
    (h, exec)
}

/// B55: Cancel takes the step out of the install, and Skip for now then leaves it.
#[test]
fn cancel_on_the_list_install_lets_the_step_be_skipped() {
    let (mut h, exec) = installing();
    click_nth(&mut h, MODS_CANCEL, 0);
    assert!(!shows(&h, MODS_INSTALLING), "the step no longer waits");
    click_nth(&mut h, BACK, 0);
    wait_for_label(&mut h, LABEL_PROFILES);
    click_nth(&mut h, NEXT, 0);
    wait_for_label(&mut h, MODS_SKIP);
    assert!(enabled(&h, MODS_SKIP), "so is Skip for now");
    assert!(
        !enabled(&h, INSTALL_ONE),
        "no second install while the first one stops"
    );
    click_nth(&mut h, MODS_SKIP, 0);
    // The stepper marks the LOD step as the current one.
    wait_until(&mut h, "the LOD step is current", |h| {
        h.query_all_by_role_and_label(egui::accesskit::Role::Label, "LOD")
            .any(|n| n.accesskit_node().aria_current() == Some(egui::accesskit::AriaCurrent::Step))
    });
    exec.release();
}

/// B55: once the cancelled run has ended the list is read again, and its end is not shown as a failure.
#[test]
fn a_cancelled_install_that_ends_reads_the_list_again() {
    let (mut h, exec) = installing();
    let reads = |exec: &Staged| {
        calls_of(&exec.inner)
            .iter()
            .filter(|c| starts(c, &["modlist", "show"]))
            .count()
    };
    click_nth(&mut h, MODS_CANCEL, 0);
    let before = reads(&exec);
    exec.release();
    wait_until(&mut h, "the list is read again", |h| {
        reads(&exec) > before && enabled(h, INSTALL_ONE)
    });
    assert!(!shows(&h, LIST_FAILED.what));
}

fn calls_of(script: &Script) -> Vec<Vec<String>> {
    script.calls.lock().unwrap().clone()
}

/// B65: while the list is put in, the profile cards are disabled, not only deaf.
#[test]
fn the_profile_cards_are_disabled_while_the_list_installs() {
    for (install, disabled) in [(Fetch::Loading, true), (Fetch::Idle, false)] {
        let state = State {
            list_install: install,
            ..made(Step::Profile)
        };
        let exec = Arc::new(Script::default());
        let h = harness(state, &exec);
        for card in ["Beautiful", "Empty"] {
            assert_eq!(
                h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
                    .accesskit_node()
                    .is_disabled(),
                disabled,
                "{card}"
            );
        }
    }
}

/// B67: the estimate there was stays after a preset, also when it cannot be read again.
#[test]
fn the_estimate_keeps_its_value_after_a_preset() {
    struct NoEstimate(Arc<Script>);
    impl Exec for NoEstimate {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            let out = self.0.run(args)?;
            if starts(args, &["lod", "estimate"]) {
                return Ok(said(String::new(), 1));
            }
            Ok(out)
        }
    }
    let script = Arc::new(Script::default());
    let page = Setup::with(made(Step::Lod)).with_quality(
        Some(Preset::Balanced),
        parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#).ok(),
    );
    let mut h = page_window(
        page,
        Jobs::new(Arc::new(NoEstimate(script.clone()))),
        [1280.0, 800.0],
    );
    press(&mut h, "High");
    wait_until(&mut h, "the estimate is read again", |_| {
        calls(&script)
            .iter()
            .any(|c| starts(c, &["lod", "estimate"]))
    });
    settle(&mut h);
    assert!(shows(&h, "About 15 min · 2.2 GB"), "the value stays");
    assert!(!shows(&h, ESTIMATE_NONE));
}

/// D4: after a failed dry run the disabled Next says why, and the LOD step counts no Mods it does not know.
#[test]
fn a_failed_dry_run_says_why_next_waits_and_lod_counts_nothing() {
    let failed = State {
        list_plan: Fetch::Failed("the list is not in this Instance".to_owned()),
        ..made(Step::Mods)
    };
    let exec = Arc::new(Script::default());
    let mut h = harness(failed.clone(), &exec);
    assert!(!enabled(&h, NEXT));
    h.get_by_label(NEXT).hover();
    wait_for_label(&mut h, MODS_UNREAD_WAIT);

    let skipped = State {
        step: Step::Lod,
        mods_later: true,
        ..failed
    };
    let h = harness(skipped, &exec);
    assert!(shows(&h, LOD_WAITS_UNREAD));
    assert!(!shows(&h, "0 mods still to install"));
}

/// D6: the facts of a card are painted inside its card, at a narrow and a wide window.
#[test]
fn the_facts_of_a_card_are_painted_in_its_card() {
    const WHY: &str = "the downloads folder of this synthetic Instance could not be read because the drive \
                       that holds it is not connected to this computer any more";
    for width in [640.0, 1280.0] {
        let state = State {
            existing: Fetch::Ready(Existing {
                profile: "Default".to_owned(),
                mods: 0,
            }),
            list_plan: Fetch::Failed(WHY.to_owned()),
            ..made(Step::Profile)
        };
        let h = page_window(
            Setup::with(state),
            Jobs::new(Arc::new(Script::default())),
            [width, 1200.0],
        );
        for (name, facts) in [("Beautiful", WHY), ("Empty", PROFILE_EMPTY_FACTS)] {
            let card = h
                .get_by_role_and_label(egui::accesskit::Role::RadioButton, name)
                .rect();
            assert!(
                card.width() > 0.0 && card.right() <= width,
                "{width}: {card:?}"
            );
            assert!(painted(&h, facts), "{width}: the {name} card says {facts}");
        }
    }
}

/// B62: a folder's field takes what its buttons leave, and the buttons stay inside the window.
#[test]
fn a_rows_path_takes_what_its_controls_leave() {
    const LONG: &str = "/mnt/a-synthetic-drive/with/a/very/long/path/that/never/fits/beside/the/controls/\
                        of/its/row/at/any/window/width/RaulsToolbox/storage";
    for width in [640.0, 1280.0] {
        let state = State {
            step: Step::Storage,
            instance_step: InstanceStep::Made,
            space: Fetch::Ready(150 * GB),
            ..configured(LONG)
        };
        let h = page_window(
            Setup::with(state),
            Jobs::new(Arc::new(Script::default())),
            [width, 800.0],
        );
        let field = h
            .get_by_role_and_label(egui::accesskit::Role::TextInput, ROW_STORAGE)
            .rect();
        let browse = h.get_by_label(BROWSE).rect();
        assert!(
            field.right() <= browse.left() + 0.5,
            "{width}: the field {field:?} runs under the buttons at {}",
            browse.left()
        );
        assert!(browse.right() <= width, "{width}: {browse:?}");
    }
}

/// B68: the banner of an installed TTW names the version its Mod folder says, as the demo's does.
#[test]
fn the_ttw_banner_names_the_installed_version() {
    let base = nvmod_testkit::TempDir::new("gui-setup-ttw-version-base");
    nvmod_testkit::BaseBuilder::steam().write(base.path());
    let storage = nvmod_testkit::TempDir::new("gui-setup-ttw-version");
    let instance = storage.path().join("instance");
    NvmodInstance::create(&instance, base.path()).unwrap();
    let folder = instance.join("mods").join(TTW_MOD);
    std::fs::create_dir_all(&folder).unwrap();
    let meta = b"[General]\r\nversion=3.4.0\r\n";
    std::fs::write(folder.join("meta.ini"), meta).unwrap();
    let state = State {
        step: Step::Ttw,
        instance_step: InstanceStep::Made,
        ttw: Choice::Chosen,
        space: Fetch::Ready(150 * GB),
        ..configured(&storage.path().to_string_lossy())
    };
    let exec = Arc::new(Script::default());
    let mut h = harness(state, &exec);
    wait_for_label(&mut h, "Tale of Two Wastelands 3.4.0");
}

/// B68: the Mods step sorts the list into the sections of its groups, the first one open.
#[test]
fn the_mods_step_shows_the_lists_sections() {
    let exec = Arc::new(Script {
        list_grouped: true,
        ..Script::default()
    });
    let mut h = page_window(Setup::with(listed()), Jobs::new(exec), [1280.0, 2000.0]);
    wait_for_label(&mut h, "Foundations");
    assert!(shows(&h, "Visuals"));
    assert!(shows(&h, "Alpha Mod"), "the first section is open");
    assert!(!shows(&h, "Bravo Mod"), "the others are folded");
    h.get_by_label("Visuals").click();
    wait_for_label(&mut h, "Bravo Mod");
}

/// D2: the Storage row says Saving while the folder is being saved, not "Not checked".
#[test]
fn the_storage_row_says_saving_while_the_folder_is_saved() {
    let mut state = made(Step::Storage);
    state.storage.save = Save::Saving;
    let exec = Arc::new(Script::default());
    let h = harness(state, &exec);
    assert!(
        h.query_all_by_label(ST_SAVING).next().is_some(),
        "the row says Saving while the save runs"
    );
}

/// A job of the wizard shows the shared bar and no other: one progress indicator, the time left at its right end.
#[test]
fn the_distant_land_build_shows_the_shared_bar_and_no_other() {
    let mut state = made(Step::Lod);
    state.far = Far::Building;
    state.far_percent = Some(40);
    state.far_phase = "terrain".into();
    let exec = Arc::new(Script::default());
    let mut h = harness(state, &exec);
    h.run_steps(4);
    assert_eq!(
        h.query_all_by_role(egui::accesskit::Role::ProgressIndicator)
            .count(),
        1
    );
    // The demo's step bar says the percent; it has no clock.
    assert!(shows(&h, "40 %"), "the percent of the bar");
}

#[test]
fn find_is_off_with_its_reason_while_it_cannot_run() {
    use crate::ui::folder::State as FolderState;
    let mut page = Setup::default();
    let view = |page: &Setup, key: Key, find: bool| {
        page.folder("x", key, "Game", (FolderState::Off, None), "none", find)
    };
    let engine = available(&detect_command());
    let idle = view(&page, Key::NewVegas, true);
    assert_eq!(
        idle.find_off.as_deref(),
        (!engine).then_some(FIND_WAITING),
        "only a Find that cannot start has a reason"
    );
    assert_eq!(view(&page, Key::NewVegas, false).find_off, None);
    page.state.finding = Some(Key::Fallout3);
    let other = view(&page, Key::NewVegas, true);
    let reason = if engine { FIND_BUSY } else { FIND_WAITING };
    assert_eq!(other.find_off.as_deref(), Some(reason));
    let own = view(&page, Key::Fallout3, true);
    assert_eq!(own.find_off.as_deref(), (!engine).then_some(FIND_WAITING));
    assert_eq!(
        view(&page, Key::TtwPackage, true).find_off,
        None,
        "the package has its own search"
    );
}
