// SPDX-License-Identifier: GPL-3.0-only
//! What the pages that read and write the configuration share: starting a [`Command`] through the jobs and reading
//! its answer, the jobs a page waits for, the folds the window keeps in its state file, and the error block. Settings,
//! System, Home, the setup wizard and the pages that read from `raul` start their commands through these.

use super::PageCx;
use crate::catalogue::{self as msg, ErrorText};
use crate::jobs::Jobs;
use crate::shell;
use crate::theme::Tokens;
use eframe::egui;
use raul_ui_model::job::{JobError, JobId};
use raul_ui_model::pages::settings::{Answer, Command, Config, Key};
use raul_ui_model::pages::ttw::{Redirected, Report};
use raul_ui_service::Output;
use raul_ui_service::dto::TtwReport;
use raul_ui_service::registry;

crate::texts!(TEXTS {
    EXITED_WITH = "raul exited with code {code}";
    STOPPED = "raul was stopped";
    UNREADABLE_RUN = "The run finished, but what it printed could not be read.";
    PHASE_STARTING = "Starting";
    PHASE_WORKING = "Working";
    PHASE_PACKAGE = "Reading the package";
    PHASE_ASSETS = "Building the files";
    PHASE_ARCHIVES = "Packing the archives";
    PHASE_POST = "Finishing the files";
    PHASE_ADD_MOD = "Adding the Mod to the Instance";
});

crate::errors!(ERRORS {
    UNREADABLE = (
        "The settings could not be read",
        "Nothing changed. The line below says why."
    );
    NOT_SAVED = (
        "That path was not saved",
        "Nothing changed. The line below says why."
    );
    WAITING = (
        "This build cannot run that command from the window yet",
        "Nothing changed."
    );
});

/// Which sections and groups are folded, by id (`false` is folded; a section not named is open).
type Folds = std::collections::BTreeMap<String, bool>;

fn folds_id() -> egui::Id {
    egui::Id::unique("settings-folds")
}

/// The section and group folds in `ctx`, for the state file.
pub fn folds(ctx: &egui::Context) -> Folds {
    ctx.data(|d| d.get_temp::<Folds>(folds_id()).unwrap_or_default())
}

/// Puts the folds read from the state file into `ctx`.
pub fn set_folds(ctx: &egui::Context, folds: Folds) {
    ctx.data_mut(|d| d.insert_temp(folds_id(), folds));
}

/// The key of a group's fold: a group is kept per page and profile (and list), named by `scope`.
fn scoped_key(scope: &str, group: &str) -> String {
    format!("{scope}\u{1f}{group}")
}

/// Whether the group `group` of `scope` was left open (`Some(true)`) or folded (`Some(false)`); `None` when the person
/// has not touched it, so the page's own start applies.
pub(crate) fn group_fold(ctx: &egui::Context, scope: &str, group: &str) -> Option<bool> {
    folds(ctx).get(&scoped_key(scope, group)).copied()
}

/// Every group fold kept for `scope`, by group name.
pub(crate) fn group_folds(ctx: &egui::Context, scope: &str) -> Folds {
    let prefix = scoped_key(scope, "");
    folds(ctx)
        .into_iter()
        .filter_map(|(k, v)| k.strip_prefix(&prefix).map(|g| (g.to_owned(), v)))
        .collect()
}

/// Remembers that the group `group` of `scope` is `open`, in the window and in the state file.
pub(crate) fn set_group_fold(ctx: &egui::Context, scope: &str, group: &str, open: bool) {
    let mut all = folds(ctx);
    all.insert(scoped_key(scope, group), open);
    set_folds(ctx, all);
}

/// Tells the shell the New Vegas folder the top bar shows, and lifts a Play block a new path may have fixed; Home
/// checks again when Play is pressed.
pub(crate) fn share_config(cx: &mut PageCx<'_>, config: &Config) {
    cx.shell.new_vegas = config.get(Key::NewVegas).map(str::to_owned);
    if config.get(Key::NewVegas).is_some() && config.get(Key::Instance).is_some() {
        let lifted = [
            msg::PLAY_NO_GAME.id,
            super::home::PLAY_NO_STORAGE.id,
            super::home::PLAY_UNREADABLE.id,
        ];
        if cx
            .shell
            .play_blocked
            .is_some_and(|b| lifted.contains(&b.id))
        {
            cx.shell.play_blocked = None;
        }
    }
}

// ---- Shared by the setup path pages: starting a command and reading its answer. ----

/// Starts `command` through the jobs, by its entry in the command registry (UI-RULES G6: the same `raul` command
/// the page shows).
///
/// # Errors
/// [`WAITING`] when the registry has no entry for it yet or marks it as waiting for its pull request,
/// [`msg::JOB_BUSY`] while another writing command runs, and [`msg::JOB_NOT_STARTED`] otherwise.
pub(crate) fn start(cx: &mut PageCx<'_>, command: &Command) -> Result<JobId, ErrorText> {
    start_then(cx, command, None)
}

/// [`start`] with a second command that runs as part of the same job once the first one went through.
pub(crate) fn start_then(
    cx: &mut PageCx<'_>,
    command: &Command,
    then: Option<&Command>,
) -> Result<JobId, ErrorText> {
    start_job(cx.jobs, &cx.shell.active_profile, command, then)
}

/// [`start_then`] without a page: the jobs and the active Profile are what a command needs, so the shell can start
/// the commands a changes dialog asks for.
pub(crate) fn start_job(
    jobs: &mut Jobs,
    active_profile: &str,
    command: &Command,
    then: Option<&Command>,
) -> Result<JobId, ErrorText> {
    let Some(entry) = registry::command(command.id).filter(|c| c.awaits.is_none()) else {
        return Err(WAITING);
    };
    let rest = registry::with_active_profile(entry, command.rest(), active_profile);
    let then = then.map(|c| {
        registry::command(c.id).map_or_else(Vec::new, |e| {
            let mut args = vec![e.action.command().to_owned()];
            args.extend(e.args(c.rest()));
            if e.action.takes_json() {
                args.push("--json".to_owned());
            }
            args
        })
    });
    // An action that is converted runs as a typed job in process (`raul_ui_service::direct`); the page reads its
    // answer the same way, so nothing above this call knows the difference.
    let started = match jobs.direct_job(command.id, &rest) {
        Some(job) if then.is_none() => {
            jobs.start_direct_as(entry.action, job, entry.writes, entry.args(rest))
        }
        _ => jobs.start_then(entry.action, entry.args(rest), then, entry.writes),
    };
    started.map_err(|e| match e {
        JobError::Busy(_) => msg::JOB_BUSY,
        JobError::Unknown(_) | JobError::NotCancellable(_) => msg::JOB_NOT_STARTED,
    })
}

/// Whether this build can start `command` from the window.
pub(crate) fn available(command: &Command) -> bool {
    registry::command(command.id).is_some_and(|c| c.awaits.is_none())
}

/// The folder of `instance` that keeps the archives the Toolbox downloaded.
pub(crate) fn download_cache(instance: &str) -> std::path::PathBuf {
    std::path::Path::new(instance).join("downloads")
}

/// Waits a moment for the reads a page just started, so its first frame shows what they found rather than a
/// flash of "Checking". Only a page's first read waits; a slow read just keeps loading.
pub(crate) fn settle(jobs: &mut Jobs) {
    jobs.wait_all(std::time::Duration::from_millis(200));
}

/// The jobs a page waits for, each with what it was for.
#[derive(Debug)]
pub(crate) struct Pending<P> {
    jobs: Vec<(P, JobId)>,
}

impl<P> Default for Pending<P> {
    fn default() -> Self {
        Pending { jobs: Vec::new() }
    }
}

impl<P: Copy + PartialEq> Pending<P> {
    /// Whether no job is awaited.
    pub(crate) fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    /// Whether a job started for `purpose` is awaited.
    pub(crate) fn has(&self, purpose: P) -> bool {
        self.jobs.iter().any(|(p, _)| *p == purpose)
    }

    /// Waits for job `id`, started for `purpose`.
    pub(crate) fn add(&mut self, purpose: P, id: JobId) {
        self.jobs.push((purpose, id));
    }

    /// The jobs that ended since the last call: what each printed, or why it could not be started.
    pub(crate) fn finished(&mut self, jobs: &Jobs) -> Vec<(P, Result<Output, String>)> {
        let mut done = Vec::new();
        self.jobs.retain(|(purpose, id)| {
            if let Some(out) = jobs.output(*id) {
                done.push((*purpose, Ok(out.clone())));
                false
            } else if let Some(why) = jobs.failure(*id) {
                done.push((*purpose, Err(why.what.clone())));
                false
            } else {
                true
            }
        });
        done
    }
}

/// How many of the last lines of standard error a failure shows.
const STDERR_LINES: usize = 20;

/// Why a command that ran did not succeed: the last lines it wrote to standard error (at most 20, each trimmed,
/// blank ones left out), or its exit code when it wrote none.
pub(crate) fn failure_of(out: &Output) -> String {
    let mut lines: Vec<&str> = out
        .stderr
        .lines()
        .rev()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(STDERR_LINES)
        .collect();
    lines.reverse();
    if lines.is_empty() {
        return match out.code {
            Some(code) => EXITED_WITH.replace("{code}", &code.to_string()),
            None => STOPPED.to_owned(),
        };
    }
    lines.join("\n")
}

/// What a finished `raul config` command answered.
pub(crate) fn config_answer(result: &Result<Output, String>) -> Result<Answer, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    raul_ui_model::pages::settings::parse(&out.stdout).map_err(|_| failure_of(out))
}

/// The configuration a finished `raul config list` printed.
pub(crate) fn read_config(result: &Result<Output, String>) -> Result<Config, String> {
    match config_answer(result)? {
        Answer::Entries(c) => Ok(c),
        Answer::Refused(r) => Err(r.message),
    }
}

/// Notices when a page is shown again after another one was, so it can read its data again.
#[derive(Debug, Default)]
pub(crate) struct Visits {
    last: Option<u64>,
    /// Whether the page has started its first read.
    pub(crate) loaded: bool,
}

impl Visits {
    /// Whether the page was away for at least one frame before this one.
    pub(crate) fn returned(&mut self, ctx: &egui::Context) -> bool {
        let now = ctx.cumulative_frame_nr();
        let back = self.last.is_some_and(|last| now > last + 1);
        self.last = Some(now);
        back
    }
}

/// How long a read may run before a page gives up on it: only a process that hangs outlives this, so the page
/// shows the error state with a Try again, and a late answer still lands and mends the page.
pub(crate) const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// What a page says when a read outlives [`READ_TIMEOUT`].
pub(crate) const NO_ANSWER: &str = "The command did not answer within 30 seconds.";

/// Whether a read that started at `started` has outlived [`READ_TIMEOUT`], judged against `now`.
pub(crate) fn read_timed_out(started: std::time::Instant, now: std::time::Instant) -> bool {
    now.duration_since(started) >= READ_TIMEOUT
}

/// An error where it occurred (UI-RULES W3, G4): what went wrong, the plain detail, and what the command said.
/// The shared error widget draws it, so its text is selectable and it has a "Copy details" button.
pub(crate) fn error_block(ui: &mut egui::Ui, t: &Tokens, e: &ErrorText, said: Option<&str>) {
    // `e.detail` is drawn once, above the headline; the lines below it are only what the command said, without the
    // hints it gives for a command line.
    let said = without_command_hints(said.unwrap_or_default());
    shell::error_widget(ui, t, e.detail, e.what, &said);
}

/// The hints that end a refusal for the command line, and what a person does in the window instead.
const COMMAND_HINTS: &[(&str, &str)] = &[
    (
        "; pass --force to remove it anyway",
        ". Turn those Mods off or remove them first.",
    ),
    (
        "; enable them first or pass --with-masters",
        ". Turn those plugins on first.",
    ),
    (
        "; run `nvmod rollback`",
        ". Check the Instance with the Doctor on the Home page.",
    ),
    ("; run `raul sort`", ". Sort the Load order on its page."),
    ("; `raul ttw --resume` continues", ". Resume continues it."),
    (
        "; remove it with `raul mods remove`",
        ". Remove it on the Mods page.",
    ),
    (
        "; disable or remove it with `raul mods`",
        ". Turn it off or remove it on the Mods page.",
    ),
];

/// What a command said, with the hints for a command line rewritten into what to do in the window (a window text
/// names no flag and no command).
pub(crate) fn without_command_hints(said: &str) -> String {
    COMMAND_HINTS
        .iter()
        .fold(said.to_owned(), |text, (hint, instead)| {
            text.replace(hint, instead)
        })
}

// ---- The TTW install's report and phases, shared by the TTW page and the setup wizard's TTW step. ----

/// The report a finished `raul ttw --json` printed, whatever its status, or why there is none.
pub(crate) fn report_of(result: &Result<Output, String>) -> Result<Report, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    let r = TtwReport::from_output(out).map_err(|e| {
        let what = e.view_error().what;
        if what.is_empty() {
            UNREADABLE_RUN.to_owned()
        } else {
            what
        }
    })?;
    let (redirected_total, redirected) = redirected_of(r.ttwright.as_ref());
    Ok(Report {
        status: r.status,
        dry_run: r.dry_run,
        plugins: r.plugins_enabled,
        files: r.files,
        resumable: r.resumable,
        tool: r.tool.map(|t| t.name),
        code: r.error.as_ref().map(|e| e.code.clone()),
        message: r.error.map(|e| e.message),
        redirected_total,
        redirected,
    })
}

/// The files the installer redirected, from its own result document: how many in all and the ones it listed.
fn redirected_of(doc: Option<&serde_json::Value>) -> (u64, Vec<Redirected>) {
    let Some(doc) = doc else {
        return (0, Vec::new());
    };
    let text = |v: &serde_json::Value, key: &str| {
        v.get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let listed: Vec<Redirected> = doc
        .get("redirected")
        .and_then(serde_json::Value::as_array)
        .map_or_else(Vec::new, |files| {
            files
                .iter()
                .map(|f| Redirected {
                    location: text(f, "location"),
                    target: text(f, "target"),
                    written_to: text(f, "written_to"),
                })
                .collect()
        });
    let total = doc
        .get("redirected_total")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0)
        .max(listed.len() as u64);
    (total, listed)
}

/// The words of a phase of the install's stream.
pub(crate) fn phase_words(phase: &str) -> &'static str {
    match phase {
        "package" => PHASE_PACKAGE,
        "assets" => PHASE_ASSETS,
        "archives" => PHASE_ARCHIVES,
        "post_install" => PHASE_POST,
        "add_mod" => PHASE_ADD_MOD,
        "" => PHASE_STARTING,
        _ => PHASE_WORKING,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_shows_the_last_twenty_lines_of_standard_error_trimmed() {
        let stderr: String = (1..=30).fold(String::new(), |mut all, n| {
            use std::fmt::Write as _;
            let _ = write!(all, "  line {n}  \n\n");
            all
        });
        let why = failure_of(&Output {
            code: Some(1),
            stdout: String::new(),
            stderr,
        });
        let lines: Vec<&str> = why.lines().collect();
        assert_eq!(lines.len(), 20, "{why}");
        assert_eq!(lines[0], "line 11");
        assert_eq!(lines[19], "line 30");
    }

    #[test]
    fn a_failure_without_standard_error_names_the_exit_code_or_the_stop() {
        let out = |code| Output {
            code,
            stdout: String::new(),
            stderr: " \n".into(),
        };
        assert_eq!(failure_of(&out(Some(1))), "raul exited with code 1");
        assert_eq!(failure_of(&out(None)), STOPPED);
    }

    #[test]
    fn a_group_fold_is_kept_per_scope() {
        let ctx = egui::Context::default();
        assert_eq!(group_fold(&ctx, "a", "g"), None);
        set_group_fold(&ctx, "a", "g", false);
        set_group_fold(&ctx, "b", "g", true);
        assert_eq!(group_fold(&ctx, "a", "g"), Some(false));
        assert_eq!(group_fold(&ctx, "b", "g"), Some(true));
        assert_eq!(group_folds(&ctx, "a").len(), 1);
    }

    #[test]
    fn the_hints_for_a_command_line_become_what_to_do_in_the_window() {
        for (said, shown) in [
            (
                "`Patch.esp` needs master(s) that are not active: Base.esp; enable them first or pass --with-masters",
                "`Patch.esp` needs master(s) that are not active: Base.esp. Turn those plugins on first.",
            ),
            (
                "active plugin(s) of other Mods need a plugin of `X`: A.esp; pass --force to remove it anyway",
                "active plugin(s) of other Mods need a plugin of `X`: A.esp. Turn those Mods off or remove them first.",
            ),
            (
                "cancelled; `raul ttw --resume` continues",
                "cancelled. Resume continues it.",
            ),
            ("nothing to hint", "nothing to hint"),
        ] {
            let got = without_command_hints(said);
            assert_eq!(got, shown);
            assert!(!got.contains("--") && !got.contains("`raul") && !got.contains("`nvmod"));
        }
    }

    fn output(code: i64, stdout: &str) -> Output {
        Output {
            code: Some(code),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        }
    }

    // The result document of the command; its `profile` field is internal and never shown.
    const TTW_RESULT: &str = concat!(
        r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"cancelled","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":true,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":{"code":"cancelled","message":"stopped","ttwright_code":"cancelled"}}}"#,
        "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"cancelled\",\"exit_code\":4,\"code\":\"cancelled\",\"message\":\"stopped\",\"resumable\":true,\"changed\":false}"
    );

    #[test]
    fn a_ttw_stream_becomes_the_report_the_page_shows() {
        let r = report_of(&Ok(output(4, TTW_RESULT))).unwrap();
        assert_eq!(r.status, raul_ui_model::events::Status::Cancelled);
        assert!(r.resumable);
        assert_eq!(r.tool.as_deref(), Some("ttwright"), "no Component version");
        assert_eq!(r.code.as_deref(), Some("cancelled"));
        assert_eq!(r.message.as_deref(), Some("stopped"));
        assert!(report_of(&Ok(output(0, "not a stream"))).is_err());
        assert_eq!(report_of(&Err("no raul".into())).unwrap_err(), "no raul");
    }

    #[test]
    fn a_phase_of_the_stream_has_its_words() {
        assert_eq!(phase_words("package"), PHASE_PACKAGE);
        assert_eq!(phase_words("something new"), PHASE_WORKING);
        assert_eq!(phase_words(""), PHASE_STARTING);
    }

    #[test]
    fn the_installers_redirected_files_are_read_from_its_result() {
        let doc = serde_json::json!({
            "redirected_total": 150,
            "redirected": [
                {"step": "asset", "location": "FNV Root", "target": "/g/Data/a.bsa", "written_to": "_ttwright_game_root/a.bsa"}
            ]
        });
        let (total, listed) = redirected_of(Some(&doc));
        assert_eq!(total, 150);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].location, "FNV Root");
        assert_eq!(redirected_of(None), (0, Vec::new()));
        assert_eq!(redirected_of(Some(&serde_json::json!({}))), (0, Vec::new()));
    }
}
