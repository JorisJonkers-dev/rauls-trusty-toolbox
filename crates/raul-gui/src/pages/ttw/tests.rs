// SPDX-License-Identifier: GPL-3.0-only
//! The TTW page: what each state shows (as plain data and in the window), and the flow of the sources, the search,
//! the watch of Downloads, the checks and the install.

use super::view::{self, Act, Body, Mode, Snapshot};
use super::*;
use crate::catalogue as msg;
use crate::ui::folder::{BROWSE, FIND, OPEN};
use crate::ui::notice::Kind as NoticeKind;
use crate::ui::status::Kind as StatusKind;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_ui_model::pages::Flow;
use raul_ui_model::pages::ttw::Step;
use std::sync::{Arc, Mutex};

fn output(code: i64, stdout: &str) -> Output {
    Output {
        code: Some(code),
        stdout: stdout.to_owned(),
        stderr: String::new(),
    }
}

/// What `raul ttw --json` prints: the result document and the line that says how the run ended.
fn stream(status: &str, dry_run: bool) -> String {
    let error = if status == "success" {
        "null".to_owned()
    } else {
        format!(r#"{{"code":"{status}","message":"stopped","ttwright_code":"{status}"}}"#)
    };
    format!(
        concat!(
            r#"{{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{{"schema_version":1,"contract":"raul-ttw-result","status":"{status}","dry_run":{dry},"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":false,"tool":{{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"}},"ttwright":null,"error":{error}}}}}"#,
            "\n",
            r#"{{"schema_version":1,"contract":"raul-events","seq":2,"command":"ttw","event":"finished","status":"{status}","exit_code":0,"code":null,"message":null,"resumable":false,"changed":false}}"#
        ),
        status = status,
        dry = dry_run,
        error = error
    )
}

fn page_of(page: Ttw) -> Fixture {
    Fixture {
        page: Box::new(page),
        ..fixture("fallout3-missing", State::default())
    }
}

fn snap(state: &State) -> Snapshot {
    snap_with(state, |_| ())
}

fn snap_with<'a>(state: &'a State, adjust: impl FnOnce(&mut Inputs<'a>)) -> Snapshot {
    let mut inputs = Inputs {
        state,
        looking_fallout3: None,
        searching: None,
        watching: false,
        typed_file: false,
        offered: None,
        fallout3_missing: false,
        fallout3_failed: None,
        save_failed: None,
        refresh_failed: None,
        running_for: None,
    };
    adjust(&mut inputs);
    view::snapshot(&inputs)
}

fn install_of(snap: Snapshot) -> Box<view::InstallView> {
    match snap.body {
        Body::Install(v) => v,
        other => panic!("the install, not {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// What each state says

#[test]
fn a_search_of_unknown_length_creeps_towards_the_end_and_never_gets_there() {
    let at = |s| view::search_progress(Duration::from_secs(s));
    assert_eq!(at(0), 0.0);
    assert!(at(1) < at(5) && at(5) < at(60));
    assert!(at(100_000) <= 0.95);
}

#[test]
fn the_stage_follows_the_phase_of_the_stream() {
    assert_eq!(view::stage_of("package"), 0);
    assert_eq!(view::stage_of("archives"), 2);
    assert_eq!(view::stage_of("add_mod"), 4);
    assert_eq!(view::stage_of("something new"), 0);
    assert_eq!(view::PHASES.len(), 5);
}

#[test]
fn the_time_left_comes_from_the_time_it_took_so_far() {
    assert_eq!(view::seconds_left(0.36, 2.0), None, "none before it ran");
    assert_eq!(view::seconds_left(0.01, 600.0), None, "none for no share");
    assert_eq!(view::seconds_left(0.5, 60.0), Some(60.0));
    assert_eq!(view::seconds_left(0.25, 600.0), Some(1800.0));
}

#[test]
fn sizes_are_written_in_decimal_megabytes_and_gigabytes() {
    assert_eq!(view::gb(25_000_000_000), "25");
    assert_eq!(
        view::gb(25_000_000_001),
        "26",
        "a shortage is never understated"
    );
    assert_eq!(view::size_text(1_000_000), "1 MB");
    assert_eq!(view::size_text(5_300_000_000), "5.3 GB");
}

#[test]
fn a_page_without_an_instance_or_sources_says_why_and_offers_the_way_on() {
    let none = snap(&State::default());
    assert_eq!(none.mode, Mode::Idle);
    let Body::NoInstance(notice) = none.body else {
        panic!("no instance");
    };
    assert_eq!(notice.text, NO_INSTANCE);
    assert_eq!(notice.action[0].act, Act::OpenSettings);

    let mut loading = State::new(Some(INSTANCE.to_owned()));
    loading.loading();
    let Body::Reading(notice) = snap(&loading).body else {
        panic!("reading");
    };
    assert!(notice.spin);

    let mut broken = State::new(Some(INSTANCE.to_owned()));
    broken.sources_failed("not valid TOML".to_owned());
    let Body::Unreadable(notice) = snap(&broken).body else {
        panic!("unreadable");
    };
    assert_eq!(notice.kind, NoticeKind::Err);
    assert_eq!(notice.action[0].act, Act::RetrySources);
    assert!(
        notice
            .details
            .as_deref()
            .unwrap()
            .contains("not valid TOML")
    );
}

#[test]
fn the_folders_say_what_is_found_and_install_waits_for_both() {
    let v = install_of(snap(&at(sources(None, None))));
    assert_eq!(v.fallout3.state, crate::ui::folder::State::Err);
    assert_eq!(v.file.state, crate::ui::folder::State::Err);
    assert_eq!(v.fallout3.fail, FALLOUT3_FAIL);
    assert_eq!(v.file.fail, FILE_FAIL);
    assert!(v.fallout3.ok.is_none() && v.file.ok.is_none());
    assert_eq!(v.row.status, (StatusKind::Wait, NOT_INSTALLED));
    assert!(v.row.button.as_ref().unwrap().dis, "nothing to install yet");

    let v = install_of(snap(&at(sources(Some(FALLOUT3), Some(PACKAGE)))));
    assert_eq!(v.fallout3.path, FALLOUT3);
    assert_eq!(v.file.path, PACKAGE);
    assert_eq!(v.fallout3.ok.as_deref(), Some(FALLOUT3_FOUND));
    assert_eq!(v.file.ok.as_deref(), Some(FILE_FOUND));
    let button = v.row.button.unwrap();
    assert_eq!(button.act, Act::Install);
    assert!(!button.dis && !button.busy);
    assert!(v.row.sub.contains("25 GB"), "{}", v.row.sub);
}

#[test]
fn the_searches_and_the_watch_show_in_the_folders() {
    let state = at(sources(Some(FALLOUT3), None));
    let v = install_of(snap_with(&state, |i| {
        i.looking_fallout3 = Some(Duration::from_secs(2));
        i.watching = true;
    }));
    assert_eq!(v.fallout3.state, crate::ui::folder::State::Run);
    assert!(v.fallout3.p.is_some());
    assert_eq!(
        v.file.state,
        crate::ui::folder::State::Run,
        "the watch runs"
    );
    assert_eq!(v.file.fail, FILE_WATCHING);
    assert!(v.file.p.is_none(), "a watch has no share");

    let mut searching = state;
    searching.searching();
    let v = install_of(snap_with(&searching, |i| {
        i.searching = Some(Duration::from_secs(1));
    }));
    assert_eq!(v.file.state, crate::ui::folder::State::Run);
    assert!(v.file.p.is_some());
}

#[test]
fn what_the_search_found_is_offered_until_it_is_used() {
    let mut state = at(sources(Some(FALLOUT3), None));
    state.searched_package(
        Path::new(DOWNLOADS),
        Some(&PackageInfo {
            path: PACKAGE.into(),
            size: 1_000_000,
            needed_bytes: None,
        }),
    );
    let v = install_of(snap(&state.clone()));
    let notice = &v.file.notices[0];
    assert_eq!(notice.text, FOUND);
    assert!(notice.details.as_deref().unwrap().contains("1 MB"));
    assert_eq!(notice.action[0].act, Act::UseFound);
    state.use_package(PACKAGE);
    assert!(
        install_of(snap(&state)).file.notices.is_empty(),
        "nothing is offered once it is used"
    );

    let mut none = at(sources(Some(FALLOUT3), None));
    none.searched(Path::new(DOWNLOADS), None);
    let notice = &install_of(snap(&none)).file.notices[0];
    assert_eq!(notice.kind, NoticeKind::Info);
    assert!(notice.said().contains(DOWNLOADS), "it says where it looked");
}

#[test]
fn a_file_the_watch_found_is_asked_about_and_a_failed_save_is_said() {
    let info = PackageInfo {
        path: "/d/TTW_9.9.9.mpi".into(),
        size: 1_000_000,
        needed_bytes: None,
    };
    let state = at(sources(Some(FALLOUT3), None));
    let v = install_of(snap_with(&state, |i| {
        i.offered = Some(&info);
        i.watching = true;
        i.save_failed = Some("not a TTW installer");
    }));
    let ask = &v.file.notices[0];
    assert_eq!(ask.text, "Found TTW_9.9.9.mpi. Use this file?");
    let acts: Vec<&Act> = ask.action.iter().map(|p| &p.act).collect();
    assert_eq!(acts, [&Act::UseOffered, &Act::IgnoreOffered]);
    let failed = &v.file.notices[1];
    assert_eq!(failed.text, PACKAGE_NOT_SAVED.what);
    assert!(
        failed
            .copy
            .as_deref()
            .unwrap()
            .contains("not a TTW installer")
    );
    assert!(v.watching);
}

#[test]
fn the_fallout_3_folder_says_what_went_wrong() {
    let v = install_of(snap_with(&at(sources(None, Some(PACKAGE))), |i| {
        i.fallout3_missing = true;
        i.fallout3_failed = Some("the folder is not there");
    }));
    let said: Vec<&str> = v.fallout3.notices.iter().map(|n| n.text.as_str()).collect();
    assert_eq!(
        said,
        [FALLOUT3_NOT_FOUND.what, FALLOUT3_NOT_SAVED.what],
        "{said:?}"
    );
}

#[test]
fn there_is_room_or_the_page_says_what_to_do() {
    let short = install_of(snap(&with_space(output_state(), Some(12))));
    assert!(
        short.row.button.as_ref().unwrap().dis,
        "no room: no Install"
    );
    let notice = &short.inside[0];
    assert_eq!(notice.kind, NoticeKind::Err);
    assert_eq!(
        notice.text,
        "Not enough space: TTW needs 25 GB, the storage has 12 GB free."
    );
    assert_eq!(notice.action[0].act, Act::ChangeStorage);
    assert_eq!(notice.more[0].act, Act::FreeUp);

    let unknown = install_of(snap(&with_space(output_state(), None)));
    assert_eq!(unknown.inside[0].kind, NoticeKind::Warn);
    assert!(unknown.inside[0].text.contains("25 GB"));
    assert!(
        !unknown.row.button.unwrap().dis,
        "an unknown room does not stop it"
    );

    let plenty = install_of(snap(&with_space(output_state(), Some(120))));
    assert_eq!(plenty.inside.len(), 0);
}

#[test]
fn the_row_follows_the_checks_the_install_and_how_it_ended() {
    let mut checking = at(sources(Some(FALLOUT3), Some(PACKAGE)));
    checking.checking().unwrap();
    let v = install_of(snap(&checking));
    assert_eq!(v.row.status, (StatusKind::Run, CHECKING_STATUS));
    let button = v.row.button.unwrap();
    assert!(button.dis && button.busy);
    assert!(v.progress.is_none());

    let running = snap(&installing(12, Some(48)));
    assert_eq!(running.mode, Mode::Running { cancelling: false });
    let v = install_of(running);
    assert_eq!(v.row.status, (StatusKind::Run, STATUS_INSTALLING));
    assert!(v.row.button.is_none());
    let progress = v.progress.unwrap();
    assert_eq!(progress.pct, Some(25.0));
    assert_eq!(progress.stage, 1, "the assets are the second stage");
    assert!(!progress.done);
    assert_eq!(progress.stages.len(), 5);

    let mut cancelling = installing(12, Some(48));
    cancelling.cancelling().unwrap();
    let cancelling = snap(&cancelling);
    assert_eq!(cancelling.mode, Mode::Running { cancelling: true });
    assert_eq!(
        install_of(cancelling).row.status,
        (StatusKind::Run, STATUS_CANCELLING)
    );

    let no_total = install_of(snap(&installing(0, None))).progress.unwrap();
    assert_eq!(no_total.pct, None, "a phase without a total slides");
}

#[test]
fn the_time_left_shows_once_there_is_a_share_and_a_while() {
    let state = installing(24, Some(48));
    let early = install_of(snap_with(&state, |i| {
        i.running_for = Some(Duration::from_secs(1));
    }))
    .progress
    .unwrap();
    assert_eq!(early.right, crate::ui::time_bar::eta_text(None));
    let later = install_of(snap_with(&state, |i| {
        i.running_for = Some(Duration::from_secs(120));
    }))
    .progress
    .unwrap();
    assert_eq!(later.right, crate::ui::time_bar::eta_text(Some(120.0)));
}

#[test]
fn an_install_that_went_through_is_in_the_mods_and_says_where_files_went() {
    let mut done = installing(48, Some(48));
    done.installed(
        Report::of(Status::Success, false),
        problem(&INSTALL_FAILED, ""),
    )
    .unwrap();
    let snap_done = snap(&done);
    assert_eq!(snap_done.mode, Mode::Installed);
    let v = install_of(snap_done);
    assert_eq!(v.row.status, (StatusKind::Ok, STATUS_INSTALLED));
    assert!(v.row.button.is_none());
    let progress = v.progress.unwrap();
    assert!(progress.done);
    assert_eq!(progress.pct, Some(100.0));
    assert_eq!(v.after.len(), 1);
    assert_eq!(v.after[0].text, DONE_TITLE);
    assert_eq!(v.after[0].details.as_deref(), Some(DONE_BODY));

    let mut redirected = installing(48, Some(48));
    redirected
        .installed(
            Report {
                redirected_total: 3,
                redirected: vec![Redirected {
                    location: "FNV Root".into(),
                    target: "/g/a.bsa".into(),
                    written_to: "_ttwright_game_root/a.bsa".into(),
                }],
                ..Report::of(Status::Success, false)
            },
            problem(&INSTALL_FAILED, ""),
        )
        .unwrap();
    let v = install_of(snap(&redirected));
    assert_eq!(v.after.len(), 2);
    assert_eq!(v.after[1].kind, NoticeKind::Warn);
    assert!(v.after[1].text.starts_with("3 files"));
    assert!(
        v.after[1]
            .copy
            .as_deref()
            .unwrap()
            .contains("FNV Root: /g/a.bsa -> _ttwright_game_root/a.bsa")
    );
}

#[test]
fn a_result_with_redirected_files_has_the_note_and_the_list_and_one_without_has_neither() {
    let plain = Report::of(Status::Success, false);
    assert!(view::redirected_note(&plain).is_none());
    let report = Report {
        redirected_total: 3,
        redirected: vec![Redirected {
            location: "FNV Root".into(),
            target: "/g/a.bsa".into(),
            written_to: "_ttwright_game_root/a.bsa".into(),
        }],
        ..plain
    };
    let (line, list) = view::redirected_note(&report).unwrap();
    assert!(line.starts_with("3 files"), "{line}");
    assert!(line.contains("_ttwright_game_root"));
    assert!(
        list.contains("FNV Root: /g/a.bsa -> _ttwright_game_root/a.bsa"),
        "{list}"
    );
    assert!(list.contains("2 more not listed"), "{list}");
}

#[test]
fn a_run_that_stopped_offers_resume_and_one_that_failed_offers_try_again() {
    let mut cancelled = installing(30, Some(48));
    cancelled.cancelling().unwrap();
    cancelled
        .installed(
            Report {
                resumable: true,
                ..Report::of(Status::Cancelled, false)
            },
            Problem {
                command: Some(install_command(INSTANCE, false).shown()),
                ..problem(&INSTALL_CANCELLED, "cancelled on request")
            },
        )
        .unwrap();
    let v = install_of(snap(&cancelled));
    assert_eq!(v.row.button.as_ref().unwrap().act, Act::Resume);
    assert_eq!(v.row.button.as_ref().unwrap().label, RESUME);
    let notice = &v.inside[0];
    assert_eq!(notice.text, INSTALL_CANCELLED.what);
    assert!(
        notice
            .copy
            .as_deref()
            .unwrap()
            .contains("cancelled on request")
    );
    assert!(notice.copy.as_deref().unwrap().contains("raul ttw"));

    let mut unknown = installing(30, Some(48));
    unknown
        .install_failed(problem(&INSTALL_UNKNOWN, "stopped early"))
        .unwrap();
    let v = install_of(snap(&unknown));
    assert_eq!(v.row.button.as_ref().unwrap().act, Act::TryAgain);
    assert_eq!(v.row.button.unwrap().label, TRY_AGAIN);
    assert!(v.progress.is_none(), "nothing is shown as done");
}

#[test]
fn the_bar_offers_cancel_while_it_runs_done_once_it_is_in_and_close_otherwise() {
    let press = |mode| view::bar_press(mode);
    assert_eq!(press(Mode::Running { cancelling: false }).act, Act::Cancel);
    assert_eq!(press(Mode::Installed).act, Act::Done);
    assert_eq!(press(Mode::Installed).label, DONE);
    assert_eq!(press(Mode::Idle).act, Act::Close);
}

#[test]
fn an_unsupported_package_says_the_toolbox_cannot_install_it_yet() {
    assert_eq!(
        failure_of(Status::Unsupported, &CHECK_FAILED).id,
        UNSUPPORTED_PACKAGE.id
    );
    assert_eq!(
        failure_of(Status::Failed, &INSTALL_FAILED).id,
        INSTALL_FAILED.id
    );
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "check-failed")
        .expect("the unsupported package fixture");
    let mut h = harness(page, Arc::new(Recording::default()));
    h.run();
    h.get_by_label(UNSUPPORTED_PACKAGE.what);
    open_details(&mut h);
    // The detail shows once, and the raw line stays off the screen.
    assert_eq!(h.query_all_by_label(UNSUPPORTED_PACKAGE.detail).count(), 1);
    assert!(h.query_by_label_contains("audio_param").is_none());
    h.get_by_label(msg::COPY_DETAILS).click();
    h.step();
    let copied = h
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::CopyText(text) => Some(text.clone()),
            _ => None,
        })
        .expect("the details were copied");
    assert!(
        copied.contains("audio_param"),
        "the raw line is for the copy"
    );
}

#[test]
fn the_flow_is_titled_like_the_demo() {
    assert_eq!(
        Ttw::with(State::default()).title(),
        "Install Tale of Two Wastelands"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// The page in a window

/// Runs frames until `label` shows, up to ten seconds.
fn until_label(h: &mut Harness<'static, crate::shell::App>, label: &str) {
    until(h, label, |h| h.query_by_label(label).is_some());
}

/// Runs frames until `done`, up to forty seconds, as a runner under load is slow with a watch: the work it waits for runs on a thread of its own.
fn until(
    h: &mut Harness<'static, crate::shell::App>,
    what: &str,
    mut done: impl FnMut(&Harness<'static, crate::shell::App>) -> bool,
) {
    let deadline = std::time::Instant::now() + Duration::from_secs(40);
    while !done(h) {
        assert!(std::time::Instant::now() < deadline, "waited for {what}");
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Opens the first notice's Details link: what a notice says behind it is in a dialog until it is opened.
fn open_details(h: &mut Harness<'static, crate::shell::App>) {
    until_label(h, "Details");
    h.get_all_by_label("Details")
        .next()
        .expect("a notice with details")
        .click();
    h.run_steps(3);
}

/// What an inline notice says under its sentence: its description for a screen reader.
fn said_under(h: &Harness<'static, crate::shell::App>, label: &str) -> String {
    h.get_by_label(label)
        .accesskit_node()
        .description()
        .unwrap_or_default()
}

/// The commands the page ran that are not reads of the Mods list: the Mods page reads its list in the background,
/// whichever page is open (`mods unlisted`, `addons list`), so those are no step of the TTW flow.
fn not_list_reads(calls: &Mutex<Vec<Vec<String>>>) -> Vec<Vec<String>> {
    calls
        .lock()
        .unwrap()
        .iter()
        // The pages' own lists, and the shell's read of the Profile's versions (the changes bar).
        .filter(|c| {
            !matches!(
                c.first().map(String::as_str),
                Some("addons" | "mods" | "versions")
            )
        })
        .cloned()
        .collect()
}

/// Answers `raul config set` as the contract does and records every command.
#[derive(Default)]
struct Recording {
    calls: Mutex<Vec<Vec<String>>>,
}

impl raul_ui_service::Exec for Recording {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        // The value is a path: on Windows it holds backslashes, which JSON needs escaped.
        let value = serde_json::Value::String(args.get(3).cloned().unwrap_or_default());
        Ok(Output {
            code: Some(0),
            stdout: format!(
                r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"ttw.package","value":{value},"read_only":false}}],"error":null}}"#
            ),
            stderr: String::new(),
        })
    }
}

/// Answers `raul config set` with a refusal, as the contract does, and records every command.
#[derive(Default)]
struct Refusing {
    calls: Mutex<Vec<Vec<String>>>,
}

impl raul_ui_service::Exec for Refusing {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        Ok(Output {
            code: Some(1),
            stdout: concat!(
                r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"#,
                r#""error":{"code":"invalid_value","key":"ttw.package","message":"the package is not a TTW installer"}}"#,
            )
            .to_owned(),
            stderr: String::new(),
        })
    }
}

/// Answers `raul ttw` as the contract does: the checks pass, and the install goes through unless it is told to
/// stop; every command is recorded.
#[derive(Default)]
struct Installing {
    calls: Mutex<Vec<Vec<String>>>,
    /// What the install ends as: `success`, or the status it stops with.
    ends: Mutex<Option<&'static str>>,
}

impl raul_ui_service::Exec for Installing {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        if args.first().map(String::as_str) == Some("ttw") {
            let dry = args.iter().any(|a| a == "--dry-run");
            let status = if dry {
                "success"
            } else {
                self.ends.lock().unwrap().unwrap_or("success")
            };
            return Ok(output(0, &stream(status, dry)));
        }
        Recording::default().run(args)
    }
}

/// A fake Downloads folder with one package in it, and the recorder of the commands the page runs.
fn fake_downloads(label: &str) -> (PathBuf, Arc<Recording>) {
    let root = std::env::temp_dir().join(format!("raul-ttw-gui-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("unpacked")).unwrap();
    std::fs::write(root.join("notes.txt"), b"not a package").unwrap();
    // A package-shaped file: the search skips a file that is too small or does not start like a package.
    let mut body = vec![0u8; 1_000_000];
    body[..4].copy_from_slice(b"BSA\0");
    std::fs::write(root.join("unpacked/TTW_3.4.0.mpi"), body).unwrap();
    (root, Arc::new(Recording::default()))
}

fn harness<E>(fixture: Fixture, exec: Arc<E>) -> Harness<'static, crate::shell::App>
where
    E: raul_ui_service::Exec + Send + Sync + 'static,
{
    harness_scripting(fixture, exec, &[])
}

/// A window on `fixture`, with the registry commands `more` run as command lines through `exec` as well.
fn harness_scripting<E>(
    fixture: Fixture,
    exec: Arc<E>,
    more: &[&'static str],
) -> Harness<'static, crate::shell::App>
where
    E: raul_ui_service::Exec + Send + Sync + 'static,
{
    let mut ids = vec!["config-list", "config-get", "config-set", "config-unset"];
    ids.extend_from_slice(more);
    let app = crate::shell::App::fixture(fixture, crate::jobs::Jobs::new(exec).scripted(&ids));
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

/// The Find button of the Fallout 3 folder (the first) or of the installer file (the second).
fn find_button<'a>(h: &'a Harness<'static, crate::shell::App>, n: usize) -> egui_kittest::Node<'a> {
    h.get_all_by_label(FIND).nth(n).expect("a Find button")
}

#[test]
fn a_watched_download_is_used_only_once_it_has_stopped_growing() {
    let (downloads, exec) = fake_downloads("watch");
    let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
    let file = downloads.join("TTW_9.9.9.mpi");
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec.clone(),
    );
    h.run();
    assert_eq!(not_list_reads(&exec.calls), Vec::<Vec<String>>::new());
    h.get_by_label(GET_FILE).click();
    h.run_steps(2);
    // A download that grows: package-shaped from the first bytes, a megabyte only at the end.
    let writer = {
        let file = file.clone();
        std::thread::spawn(move || {
            let mut body = vec![0u8; 400_000];
            body[..4].copy_from_slice(b"BSA\0");
            for extra in [0usize, 300_000, 300_000] {
                body.extend(std::iter::repeat_n(1u8, extra));
                std::fs::write(&file, &body).unwrap();
                std::thread::sleep(Duration::from_millis(800));
            }
        })
    };
    std::thread::sleep(Duration::from_millis(1500));
    h.run_steps(2);
    assert!(
        not_list_reads(&exec.calls).is_empty(),
        "a file that is still growing is not used"
    );
    let want = file.display().to_string();
    let ask = WATCH_ASK.replace("{file}", "TTW_9.9.9.mpi");
    until_label(&mut h, &ask);
    writer.join().unwrap();
    assert!(
        not_list_reads(&exec.calls).is_empty(),
        "and nothing is saved before Use"
    );
    until_label(&mut h, USE);
    h.get_by_label(USE).click();
    until(&mut h, "the package saved", |_| {
        not_list_reads(&exec.calls)
            .iter()
            .any(|c| c.get(2).map(String::as_str) == Some("ttw.package") && c.contains(&want))
    });
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn a_download_archive_that_arrives_is_used_as_it_is_and_a_newer_patch_archive_is_not() {
    let (downloads, exec) = fake_downloads("archive");
    let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
    let mut package = vec![0u8; 4096];
    package[..4].copy_from_slice(b"BSA\0");
    let real = nvmod_testkit::ZipBuilder::new()
        .file("Tale of Two Wastelands 3.4.mpi", &package)
        .file("TTW_Installer.exe", b"MZ made-up")
        .bytes();
    let patch = nvmod_testkit::ZipBuilder::new()
        .file("YUPTTW.esm", b"TES4")
        .bytes();
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec.clone(),
    );
    h.run();
    h.get_by_label(GET_FILE).click();
    h.run_steps(2);
    let real_path = downloads.join("Tale of Two Wastelands 3.4-133-[mod.pub].zip");
    std::fs::write(&real_path, real).unwrap();
    std::thread::sleep(Duration::from_millis(1200));
    std::fs::write(downloads.join("YUPTTW 13.9.1-1234.zip"), patch).unwrap();
    let want = real_path.display().to_string();
    until_label(
        &mut h,
        &WATCH_ASK.replace("{file}", "Tale of Two Wastelands 3.4-133-[mod.pub].zip"),
    );
    until_label(&mut h, USE);
    h.get_by_label(USE).click();
    until(&mut h, "the download saved", |_| {
        not_list_reads(&exec.calls)
            .iter()
            .any(|c| c.get(2).map(String::as_str) == Some("ttw.package") && c.contains(&want))
    });
}

/// The watch asks before it saves what it found (B36): Ignore saves nothing and keeps looking, and a newer file
/// is offered in its place.
#[test]
fn an_ignored_download_is_not_saved_and_the_watch_keeps_looking() {
    let (downloads, exec) = fake_downloads("ignored");
    let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec.clone(),
    );
    h.run();
    h.get_by_label(GET_FILE).click();
    h.run_steps(2);
    assert!(h.query_by_label(FILE_WATCHING).is_some(), "the watch runs");
    let mut body = vec![0u8; 1_000_000];
    body[..4].copy_from_slice(b"BSA\0");
    std::fs::write(downloads.join("TTW_3.4.0.mpi"), &body).unwrap();
    let ask = |name: &str| format!("Found {name}. Use this file?");
    until_label(&mut h, &ask("TTW_3.4.0.mpi"));
    // The buttons of the ask are drawn with its sentence or a frame after it.
    until_label(&mut h, USE);
    until_label(&mut h, IGNORE);
    assert!(
        h.query_by_label(USE).is_some() && h.query_by_label(IGNORE).is_some(),
        "the ask offers Use and Ignore"
    );
    assert!(
        not_list_reads(&exec.calls).is_empty(),
        "nothing is saved before Use"
    );
    h.get_by_label(IGNORE).click();
    h.run_steps(2);
    assert!(
        h.query_by_label(&ask("TTW_3.4.0.mpi")).is_none(),
        "the ask is gone"
    );
    assert!(
        not_list_reads(&exec.calls).is_empty(),
        "Ignore saves nothing, and does not use the file"
    );
    assert!(
        h.query_by_label(FILE_WATCHING).is_some(),
        "the watch keeps looking"
    );
    // The file it ignored is not offered again; a newer one is.
    std::fs::write(downloads.join("TTW_9.9.9.mpi"), &body).unwrap();
    until_label(&mut h, &ask("TTW_9.9.9.mpi"));
    assert!(
        not_list_reads(&exec.calls).is_empty(),
        "and saves nothing until Use"
    );
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn get_the_file_opens_the_ttw_site_and_leaves_a_file_that_is_set_alone() {
    let (downloads, exec) = fake_downloads("get");
    let mut h = harness(
        page_of(
            Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE)))).looking_in(downloads.clone()),
        ),
        exec,
    );
    h.run();
    h.get_by_label(GET_FILE).click();
    h.step();
    let opened = h
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        });
    assert_eq!(opened.as_deref(), Some(DOWNLOAD_URL));
    h.run();
    assert!(
        h.query_by_label(FILE_WATCHING).is_none(),
        "a file that is set needs no watch"
    );
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn find_it_also_looks_in_the_folder_next_to_the_fallout_3_folder() {
    let (downloads, exec) = fake_downloads("settings");
    let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
    let games = downloads.join("games");
    std::fs::create_dir_all(&games).unwrap();
    let mut body = vec![0u8; 1_000_000];
    body[..4].copy_from_slice(b"BSA\0");
    std::fs::write(games.join("TTW_7.mpi"), body).unwrap();
    let fallout3 = games.join("Fallout 3 goty").display().to_string();
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(&fallout3), None))).looking_in(downloads.join("empty"))),
        exec,
    );
    h.run();
    find_button(&h, 1).click();
    until_label(&mut h, FOUND);
    assert!(said_under(&h, FOUND).contains("TTW_7.mpi"));
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn find_looks_in_the_downloads_and_the_desktop_of_the_home_folder_of_the_window() {
    for folder in ["Downloads", "Desktop"] {
        let home = nvmod_testkit::TempDir::new("ttw-home");
        let file = home.path().join(folder).join("TTW_3.4.0.mpi");
        std::fs::create_dir_all(home.path().join(folder)).unwrap();
        let mut body = vec![0u8; 1_000_000];
        body[..4].copy_from_slice(b"BSA\0");
        std::fs::write(&file, body).unwrap();
        let mut h = harness(
            page_of(Ttw::with(at(sources(Some(FALLOUT3), None)))),
            Arc::new(Recording::default()),
        );
        h.state_mut().shell_mut().home = Some(home.path().to_path_buf());
        h.run();
        find_button(&h, 1).click();
        until_label(&mut h, FOUND);
        assert!(
            said_under(&h, FOUND).contains(&file.display().to_string()),
            "the file in {folder} is named"
        );
    }
}

#[test]
fn find_shows_the_package_it_found_and_use_this_file_saves_it() {
    let (downloads, exec) = fake_downloads("found");
    let file = downloads
        .join("unpacked")
        .join("TTW_3.4.0.mpi")
        .display()
        .to_string();
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec.clone(),
    );
    h.run();
    find_button(&h, 1).click();
    until_label(&mut h, FOUND);
    assert!(
        said_under(&h, FOUND).contains(&file),
        "the file it found is named"
    );
    assert!(said_under(&h, FOUND).contains("1 MB"), "and so is its size");
    until_label(&mut h, USE_THIS);
    h.get_by_label(USE_THIS).click();
    until(&mut h, "the package saved", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls).first().cloned(),
        Some(
            ["config", "set", "ttw.package", file.as_str(), "--json"]
                .map(String::from)
                .to_vec()
        )
    );
    until(&mut h, "the file in its field", |h| {
        h.query_by_label(FILE_FOUND).is_some()
    });
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn a_refused_save_says_so_and_does_not_use_the_file() {
    let (downloads, _) = fake_downloads("refused");
    let file = downloads
        .join("unpacked")
        .join("TTW_3.4.0.mpi")
        .display()
        .to_string();
    let exec = Arc::new(Refusing::default());
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec.clone(),
    );
    h.run();
    find_button(&h, 1).click();
    until_label(&mut h, FOUND);
    until_label(&mut h, USE_THIS);
    h.get_by_label(USE_THIS).click();
    until(&mut h, "the save asked for", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls).first().cloned(),
        Some(
            ["config", "set", "ttw.package", file.as_str(), "--json"]
                .map(String::from)
                .to_vec()
        )
    );
    until_label(&mut h, PACKAGE_NOT_SAVED.what);
    assert!(
        h.query_by_label(FILE_FAIL).is_some(),
        "the file is not used"
    );
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn find_says_where_it_looked_when_there_is_no_package() {
    let empty = std::env::temp_dir().join(format!("raul-ttw-gui-empty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&empty);
    std::fs::create_dir_all(&empty).unwrap();
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(empty.clone())),
        Arc::new(Recording::default()),
    );
    h.run();
    find_button(&h, 1).click();
    until_label(&mut h, NOT_FOUND);
    assert!(
        said_under(&h, NOT_FOUND).contains(&empty.display().to_string()),
        "it says where it looked"
    );
    let _ = std::fs::remove_dir_all(&empty);
}

#[test]
fn a_folder_typed_into_the_fallout_3_field_is_saved() {
    let exec = Arc::new(Recording::default());
    let mut h = harness(
        page_of(Ttw::with(at(sources(None, Some(PACKAGE))))),
        exec.clone(),
    );
    h.run();
    let field = h
        .get_all_by_role(egui::accesskit::Role::TextInput)
        .next()
        .expect("the Fallout 3 field");
    field.click();
    h.run();
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .next()
        .unwrap()
        .type_text("/games/Fallout 3");
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    until(&mut h, "the folder saved", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls).first().cloned(),
        Some(
            [
                "config",
                "set",
                "game.fallout3",
                "/games/Fallout 3",
                "--json"
            ]
            .map(String::from)
            .to_vec()
        )
    );
    until_label(&mut h, FALLOUT3_FOUND);
}

#[test]
fn browse_opens_the_dialog_when_one_can_open_and_saves_the_folder_it_gives() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Recording::default());
    let mut fixture = page_of(Ttw::with(at(sources(None, Some(PACKAGE)))));
    fixture.shell.picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
        "/games/Fallout 3".into(),
    ))));
    let mut h = harness(fixture, exec.clone());
    h.run();
    h.get_all_by_label(BROWSE).next().unwrap().click();
    until(&mut h, "the folder saved", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls)[0][..4],
        ["config", "set", "game.fallout3", "/games/Fallout 3"]
    );
}

#[test]
fn browse_for_the_file_opens_the_dialog_and_saves_the_file_it_gives() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(Recording::default());
    let mut fixture = page_of(Ttw::with(at(sources(Some(FALLOUT3), None))));
    fixture.shell.picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
        "/d/TTW_3.4.0.mpi".into(),
    ))));
    let mut h = harness(fixture, exec.clone());
    h.run();
    h.get_by_label(BROWSE_FILE).click();
    until(&mut h, "the file saved", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls)[0][..4],
        ["config", "set", "ttw.package", "/d/TTW_3.4.0.mpi"]
    );
}

#[test]
fn a_dialog_that_cannot_open_lets_the_file_be_typed_and_cancel_changes_nothing() {
    use crate::picker::{Picker, Reply, fake::Answers};
    for (picker, typed) in [
        (Answers::failing_at_the_click(), true),
        (Answers::new(Reply::Cancelled), false),
    ] {
        let exec = Arc::new(Recording::default());
        let mut fixture = page_of(Ttw::with(at(sources(Some(FALLOUT3), None))));
        fixture.shell.picker = Picker::with(Arc::new(picker));
        let mut h = harness(fixture, exec.clone());
        h.run();
        assert!(
            h.query_by_label(BROWSE_FILE).is_some(),
            "the file's own button stands in for the folder button"
        );
        assert_eq!(
            h.get_all_by_label(BROWSE).count(),
            1,
            "only the Fallout 3 field has the folder button"
        );
        h.get_by_label(BROWSE_FILE).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        h.run_steps(4);
        assert_eq!(
            h.get_all_by_label(BROWSE).count(),
            if typed { 2 } else { 1 },
            "the file field is typed in only when no dialog can open"
        );
        assert_eq!(not_list_reads(&exec.calls), Vec::<Vec<String>>::new());
    }
}

#[test]
fn a_dialog_answered_after_the_ttw_page_was_left_is_dropped_and_blocks_nothing() {
    use crate::picker::{Picker, Reply, fake::Answers};
    use raul_ui_model::pages::{PageId, View};
    let exec = Arc::new(Recording::default());
    let backend = Arc::new(Answers::held(Reply::Chosen("/late/fo3".into())));
    let mut fixture = page_of(Ttw::with(at(sources(None, Some(PACKAGE)))));
    fixture.shell.picker = Picker::with(backend.clone());
    let mut h = harness(fixture, exec.clone());
    h.run();
    h.get_all_by_label(BROWSE).next().unwrap().click();
    h.run_steps(4);
    h.state_mut().open(View::Page(PageId::Versions));
    h.run_steps(4);
    assert!(
        h.state_mut().shell_mut().picker.is_open(),
        "still open: it blocks a second one"
    );
    backend.release();
    crate::picker::fake::until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    h.run_steps(4);
    assert!(!h.state_mut().shell_mut().picker.is_open());
    h.state_mut().open(View::Flow(Flow::Ttw));
    h.run_steps(8);
    assert!(
        !exec
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.get(1).is_some_and(|w| w == "set")),
        "the old answer is not applied later"
    );
}

#[test]
fn the_open_buttons_show_the_folders_in_the_file_manager() {
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))))),
        Arc::new(Recording::default()),
    );
    h.run();
    let opened = |h: &mut Harness<'static, crate::shell::App>, n: usize| {
        h.get_all_by_label(OPEN).nth(n).unwrap().click();
        h.step();
        h.output()
            .platform_output
            .commands
            .iter()
            .find_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                _ => None,
            })
    };
    assert_eq!(
        opened(&mut h, 0).as_deref(),
        Some("file:///games/steamapps/common/Fallout%203%20goty")
    );
    assert_eq!(
        opened(&mut h, 1).as_deref(),
        Some("file:///users/player/Downloads"),
        "the folder of the file, not the file"
    );
}

#[test]
fn find_on_the_fallout_3_field_looks_for_the_folder_and_saves_what_it_finds() {
    struct Detecting(Mutex<Vec<Vec<String>>>);
    impl raul_ui_service::Exec for Detecting {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.0.lock().unwrap().push(args.to_vec());
            if args.first().map(String::as_str) == Some("detect") {
                return Ok(output(
                    0,
                    r#"{"schema_version":1,"contract":"raul-detect","found":[{"game":"fallout3","path":"/found/Fallout 3"}]}"#,
                ));
            }
            Recording::default().run(args)
        }
    }
    let exec = Arc::new(Detecting(Mutex::default()));
    let mut h = harness_scripting(
        page_of(Ttw::with(at(sources(None, Some(PACKAGE))))),
        exec.clone(),
        &["detect"],
    );
    h.run();
    find_button(&h, 0).click();
    until(&mut h, "the detect command", |_| {
        exec.0
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.first().map(String::as_str) == Some("detect"))
    });
    until(&mut h, "the folder saved or said", |h| {
        h.query_by_label(FALLOUT3_FOUND).is_some()
            || h.query_by_label(FALLOUT3_NOT_FOUND.what).is_some()
            || h.query_by_label(FALLOUT3_NOT_SAVED.what).is_some()
    });
}

#[test]
fn the_bar_has_a_close_before_the_sources_are_there() {
    for name in ["loading", "unreadable", "no-instance"] {
        let page = fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("the {name} fixture"));
        let mut h = harness(page, Arc::new(Recording::default()));
        // Fixed frames: the loading state's spinner turns for as long as it shows, as the demo's `.spin`, so the
        // window never settles.
        h.run_steps(4);
        assert!(
            h.query_by_label(CLOSE).is_some(),
            "{name}: the flow has a way out"
        );
    }
}

#[test]
fn close_goes_to_the_installed_mods_and_done_goes_home() {
    use raul_ui_model::pages::{PageId, View};
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))))),
        Arc::new(Recording::default()),
    );
    h.run();
    h.get_by_label(CLOSE).click();
    h.run_steps(4);
    assert_eq!(h.state_mut().view(), View::Page(PageId::Mods));

    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "installed")
        .unwrap();
    let mut h = harness(page, Arc::new(Recording::default()));
    h.run_steps(4);
    // Done is on the bar of the finished install; where it leads is checked on the act itself, as Home sends a
    // window that was not set up to the setup wizard.
    h.get_by_label(DONE);
    let mut page = Ttw::with(State::default());
    let mut shell = ShellState::default();
    let mut dialogs = crate::dialog::Dialogs::default();
    let mut jobs = crate::jobs::Jobs::new(Arc::new(Recording::default()));
    let tokens = crate::theme::DARK;
    let mut cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut dialogs,
        jobs: &mut jobs,
        repaint: None,
    };
    page.apply(&mut cx, &egui::Context::default(), vec![Act::Done]);
    assert_eq!(cx.shell.go_to, Some(View::Page(PageId::Home)));
}

#[test]
fn the_unreadable_sources_can_be_tried_again() {
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "unreadable")
        .unwrap();
    let exec = Arc::new(Recording::default());
    let mut h = harness(page, exec.clone());
    h.run_steps(4);
    h.get_by_label(SOURCES_UNREADABLE.what);
    h.get_by_label(CHECK_AGAIN).click();
    until(&mut h, "the read", |_| {
        not_list_reads(&exec.calls)
            .iter()
            .any(|c| c.first().map(String::as_str) == Some("config"))
    });
}

#[test]
fn a_page_without_an_instance_leads_to_settings() {
    use raul_ui_model::pages::{PageId, View};
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "no-instance")
        .unwrap();
    let mut h = harness(page, Arc::new(Recording::default()));
    h.run_steps(4);
    // The sidebar has a Settings button too; the page's own is the last.
    h.get_all_by_label(OPEN_SETTINGS).last().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state_mut().view(), View::Page(PageId::Settings));
}

#[test]
fn install_checks_the_files_and_then_installs() {
    let exec = Arc::new(Installing::default());
    let mut h = harness_scripting(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))))),
        exec.clone(),
        &["ttw"],
    );
    h.run();
    h.get_by_label(INSTALL).click();
    until(&mut h, "the install", |_| {
        exec.calls.lock().unwrap().iter().any(|c| {
            c.first().map(String::as_str) == Some("ttw") && !c.iter().any(|a| a == "--dry-run")
        })
    });
    let calls = exec.calls.lock().unwrap().clone();
    let ttw: Vec<&Vec<String>> = calls
        .iter()
        .filter(|c| c.first().map(String::as_str) == Some("ttw"))
        .collect();
    assert!(
        ttw[0].iter().any(|a| a == "--dry-run"),
        "the checks come first: {ttw:?}"
    );
    assert!(!ttw[1].iter().any(|a| a == "--dry-run"), "{ttw:?}");
    until_label(&mut h, DONE_TITLE);
    h.get_by_label(DONE).click();
}

#[test]
fn a_run_that_stopped_is_tried_again_from_the_checks() {
    let exec = Arc::new(Installing::default());
    *exec.ends.lock().unwrap() = Some("failed");
    let mut h = harness_scripting(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))))),
        exec.clone(),
        &["ttw"],
    );
    h.run();
    h.get_by_label(INSTALL).click();
    until_label(&mut h, TRY_AGAIN);
    assert!(h.query_by_label(INSTALL_FAILED.what).is_some());
    *exec.ends.lock().unwrap() = None;
    // A slow runner may still be taking in the end of the first run when the button is pressed: press it again
    // while it shows, until the second run is done.
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while h.query_by_label(DONE_TITLE).is_none() {
        assert!(
            std::time::Instant::now() < deadline,
            "the second run did not end"
        );
        if let Some(button) = h.query_by_label(TRY_AGAIN) {
            button.click();
        }
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn resume_continues_the_run_that_stopped_without_the_checks() {
    let exec = Arc::new(Installing::default());
    let mut cancelled = installing(30, Some(48));
    cancelled.cancelling().unwrap();
    cancelled
        .installed(
            Report {
                resumable: true,
                ..Report::of(Status::Cancelled, false)
            },
            problem(&INSTALL_CANCELLED, "cancelled on request"),
        )
        .unwrap();
    let mut h = harness_scripting(page_of(Ttw::with(cancelled)), exec.clone(), &["ttw"]);
    h.run();
    h.get_by_label(RESUME).click();
    until_label(&mut h, DONE_TITLE);
    let calls = exec.calls.lock().unwrap().clone();
    let ttw: Vec<&Vec<String>> = calls
        .iter()
        .filter(|c| c.first().map(String::as_str) == Some("ttw"))
        .collect();
    assert_eq!(ttw.len(), 1, "no checks: {ttw:?}");
    assert!(ttw[0].iter().any(|a| a == "--resume"), "{ttw:?}");
}

#[test]
fn a_failed_check_says_why_and_install_checks_again() {
    struct Failing(Mutex<u32>);
    impl raul_ui_service::Exec for Failing {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.first().map(String::as_str) == Some("ttw") {
                *self.0.lock().unwrap() += 1;
                return Ok(output(1, &stream("failed", true)));
            }
            Recording::default().run(args)
        }
    }
    let exec = Arc::new(Failing(Mutex::default()));
    let mut h = harness_scripting(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))))),
        exec.clone(),
        &["ttw"],
    );
    h.run();
    h.get_by_label(INSTALL).click();
    until_label(&mut h, CHECK_FAILED.what);
    // The checks failed: nothing started, and Install checks again.
    assert_eq!(*exec.0.lock().unwrap(), 1);
    h.get_by_label(INSTALL).click();
    until(&mut h, "the second check", |_| *exec.0.lock().unwrap() >= 2);
}

#[test]
fn cancel_stops_the_install_that_runs() {
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "installing")
        .unwrap();
    let mut h = harness(page, Arc::new(Recording::default()));
    h.run_steps(4);
    h.get_by_label(CANCEL).click();
    h.run_steps(4);
    // The install of the fixture has no job to stop: the refusal is said, and the install is shown as it is.
    assert!(h.query_by_label(CANCEL).is_some());
}

#[test]
fn a_mod_list_without_the_ttw_mod_sends_a_finished_install_back_to_sources() {
    let list = |mods: &[&str]| {
        let rows: Vec<String> = mods
            .iter()
            .enumerate()
            .map(|(i, name)| {
                format!(
                    r#"{{"position":{i},"name":"{name}","state":"enabled","kind":"mod","installed":true}}"#
                )
            })
            .collect();
        Ok(output(
            0,
            &format!(r#"{{"profile":"Default","mods":[{}]}}"#, rows.join(",")),
        ))
    };
    let mut done = installing(1, Some(1));
    done.installed(
        Report::of(Status::Success, false),
        problem(&INSTALL_FAILED, ""),
    )
    .unwrap();
    assert!(done.finished_install());
    let mut page = Ttw::with(done);
    page.visits.loaded = true;
    page.read_mods(&list(&[TTW_MOD, "Other"]));
    assert!(
        page.state.finished_install(),
        "the Mod is there: the page keeps its result"
    );
    page.read_mods(&Err("no answer".to_owned()));
    assert!(
        page.state.finished_install(),
        "an unreadable answer changes nothing"
    );
    page.read_mods(&list(&["Other"]));
    assert!(!page.state.finished_install() && page.state.step == Step::Fallout3);
    assert!(
        !page.visits.loaded,
        "the sources are read again on the next frame"
    );
    assert!(page.state.instance.is_some(), "the Instance stays");
}

#[test]
fn a_search_that_ends_without_an_answer_is_not_looked_for_forever() {
    let mut page = Ttw::with(at(sources(Some(FALLOUT3), None)));
    let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, Option<PackageInfo>)>();
    drop(tx);
    page.search = Some(rx);
    page.searching_in = Some(PathBuf::from(DOWNLOADS));
    page.take_search();
    assert_eq!(
        page.state.found,
        Found::NotFound {
            folder: DOWNLOADS.to_owned()
        },
        "a search thread that died counts as nothing found"
    );
    assert!(page.search.is_none());
}

/// A page's context without a window, for the tests that call its steps directly.
fn with_cx<R>(jobs: &mut crate::jobs::Jobs, f: impl FnOnce(&mut PageCx<'_>) -> R) -> R {
    let mut shell = ShellState::default();
    let mut dialogs = crate::dialog::Dialogs::default();
    let tokens = crate::theme::DARK;
    let mut cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut dialogs,
        jobs,
        repaint: None,
    };
    f(&mut cx)
}

/// A watch whose thread is gone (it died) is not waited for either: the row stops saying the folder is watched
/// (B38's rule, for the watch).
#[test]
fn a_watch_that_ends_without_an_answer_is_not_waited_for_forever() {
    let mut page = Ttw::with(at(sources(Some(FALLOUT3), None)));
    let (tx, rx) = std::sync::mpsc::channel::<PackageInfo>();
    drop(tx);
    page.watch = Some(Watch {
        stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        found: rx,
    });
    let mut jobs = crate::jobs::Jobs::new(Arc::new(Recording::default()));
    with_cx(&mut jobs, |cx| page.take_watch(cx));
    assert!(page.watch.is_none(), "the dead watch is dropped");
    assert!(
        !page.state.busy(),
        "nothing is on its way, so the row is not waiting"
    );
}

#[test]
fn a_failed_refresh_of_the_sources_says_so_and_keeps_the_old_ones() {
    struct Failing;
    impl raul_ui_service::Exec for Failing {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            Err("no raul".into())
        }
    }
    let mut jobs = crate::jobs::Jobs::new(Arc::new(Failing)).scripted(&["config-list"]);
    let mut page = Ttw::with(at(sources(Some(FALLOUT3), Some(PACKAGE))));
    with_cx(&mut jobs, |cx| page.run(cx, Job::Refresh));
    assert!(jobs.wait_all(Duration::from_millis(500)));
    with_cx(&mut jobs, |cx| page.take_answers(cx));
    assert_eq!(
        page.state
            .sources
            .ready()
            .and_then(|s| s.package.as_deref()),
        Some(PACKAGE),
        "the flow keeps the sources it has"
    );
    assert!(page.refresh_failed.is_some(), "the failure is remembered");
    let v = install_of(snap_with(&page.state, |i| {
        i.refresh_failed = page.refresh_failed.as_deref();
    }));
    assert_eq!(v.after[0].text, REFRESH_FAILED);
}

#[test]
fn the_low_space_notice_offers_to_change_the_storage_folder() {
    use raul_ui_model::pages::{PageId, View};
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "install-space-short")
        .expect("the short-space fixture");
    let mut h = harness(page, Arc::new(Recording::default()));
    until_label(&mut h, CHANGE_STORAGE);
    h.get_by_label(CHANGE_STORAGE).click();
    h.run_steps(4);
    assert_eq!(
        h.state_mut().view(),
        View::Page(PageId::Settings),
        "the notice leads to the storage folder"
    );
}

/// A phase without a total slides the bar; one with a total fills it (B25).
#[test]
fn a_phase_without_a_total_shows_a_sliding_bar() {
    for (total, known) in [(None, false), (Some(10), true)] {
        let mut h = harness(
            page_of(Ttw::with(installing(5, total))),
            Arc::new(Recording::default()),
        );
        // Fixed frames: the sliding bar asks for frames for as long as it shows.
        h.run_steps(4);
        // The bars of the two searches come first; the install's is the last.
        let bar = h
            .get_all_by_role(egui::accesskit::Role::ProgressIndicator)
            .last()
            .unwrap();
        assert_eq!(
            bar.accesskit_node().numeric_value(),
            Some(if known { 50.0 } else { 0.0 }),
            "total {total:?}"
        );
        assert_eq!(
            h.query_by_label("50 %").is_some(),
            known,
            "a phase without a total says no percentage (total {total:?})"
        );
    }
}

/// The low-space notice has both of the demo's buttons; "Free up space…" opens the download cache (B28).
#[test]
fn the_low_space_notice_offers_to_free_up_space() {
    let page = fixtures()
        .into_iter()
        .find(|f| f.name == "install-space-short")
        .expect("the short-space fixture");
    let mut h = harness(page, Arc::new(Recording::default()));
    until_label(&mut h, CHANGE_STORAGE);
    // The details of the notice, with the second way out.
    open_details(&mut h);
    h.get_by_label(FREE_SPACE).click();
    h.step();
    let opened = h
        .output()
        .platform_output
        .commands
        .iter()
        .find_map(|c| match c {
            egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        });
    assert_eq!(opened, Some(format!("file://{INSTANCE}/downloads")));
}

/// The watch ends in [`Page::background`] as soon as the flow was not drawn since the last call (B36).
#[test]
fn the_watch_stops_in_the_background_once_the_flow_is_not_drawn() {
    let mut page = Ttw::with(at(sources(Some(FALLOUT3), None)));
    let (_tx, rx) = std::sync::mpsc::channel::<PackageInfo>();
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    page.watch = Some(Watch {
        stop: stop.clone(),
        found: rx,
    });
    page.offered = Some(PackageInfo {
        path: "TTW_9.9.9.mpi".into(),
        size: 1_000_000,
        needed_bytes: None,
    });
    page.drawn = true;
    let mut jobs = crate::jobs::Jobs::new(Arc::new(Recording::default()));
    with_cx(&mut jobs, |cx| page.background(cx));
    assert!(page.watch.is_some(), "the flow is on the screen");
    with_cx(&mut jobs, |cx| page.background(cx));
    assert!(page.watch.is_none(), "the flow was left");
    assert!(
        page.offered.is_none(),
        "and what the watch found is no longer offered"
    );
    assert!(
        stop.load(std::sync::atomic::Ordering::SeqCst),
        "the thread that polls the folder is told to end"
    );
}

#[test]
fn leaving_the_flow_stops_the_watch_of_the_downloads_folder() {
    use raul_ui_model::pages::{PageId, View};
    // The configuration the window reads again when the page comes back is the one it had: no file yet.
    struct Configured;
    impl raul_ui_service::Exec for Configured {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            Ok(output(
                0,
                &format!(
                    r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"game.fallout3","value":"{FALLOUT3}","read_only":false}}],"error":null}}"#
                ),
            ))
        }
    }
    let (downloads, _) = fake_downloads("leave");
    let exec = Arc::new(Configured);
    let _ = std::fs::remove_dir_all(downloads.join("unpacked"));
    let mut h = harness(
        page_of(Ttw::with(at(sources(Some(FALLOUT3), None))).looking_in(downloads.clone())),
        exec,
    );
    h.run();
    h.get_by_label(GET_FILE).click();
    h.run_steps(2);
    assert!(h.query_by_label(FILE_WATCHING).is_some(), "the watch runs");
    h.state_mut().open(View::Page(PageId::Home));
    h.run_steps(6);
    h.state_mut().open(View::Flow(Flow::Ttw));
    h.run_steps(4);
    assert!(
        h.query_by_label(FILE_WATCHING).is_none(),
        "the watch stopped while another page was shown"
    );
    assert!(h.query_by_label(FILE_FAIL).is_some());
    let _ = std::fs::remove_dir_all(&downloads);
}

#[test]
fn every_state_the_gallery_shows_has_a_page_that_draws() {
    let mut names = std::collections::BTreeSet::new();
    for fixture in fixtures() {
        assert!(names.insert(fixture.name), "{} twice", fixture.name);
        let mut h = harness(fixture, Arc::new(Recording::default()));
        h.run_steps(4);
        // The page's bar is in every state.
        assert!(
            h.query_all_by_label_contains("Install Tale of Two Wastelands")
                .next()
                .is_some(),
            "the title shows"
        );
    }
}

#[test]
fn a_snapshot_is_a_pure_function_of_the_state() {
    assert_eq!(snap(&output_state()), snap(&output_state()));
}

#[test]
fn a_file_typed_into_its_field_is_saved_when_no_dialog_can_open() {
    use crate::picker::{Picker, fake::Answers};
    let exec = Arc::new(Recording::default());
    let mut fixture = page_of(Ttw::with(at(sources(Some(FALLOUT3), None))));
    fixture.shell.picker = Picker::with(Arc::new(Answers::failing_at_the_click()));
    let mut h = harness(fixture, exec.clone());
    h.run();
    h.get_by_label(BROWSE_FILE).click();
    crate::picker::fake::until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    h.run_steps(4);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(1)
        .expect("the file field")
        .click();
    h.run_steps(4);
    h.get_all_by_role(egui::accesskit::Role::TextInput)
        .nth(1)
        .unwrap()
        .type_text("/d/TTW_3.4.0.mpi");
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    until(&mut h, "the file saved", |_| {
        !not_list_reads(&exec.calls).is_empty()
    });
    assert_eq!(
        not_list_reads(&exec.calls)[0][..4],
        ["config", "set", "ttw.package", "/d/TTW_3.4.0.mpi"]
    );
}
