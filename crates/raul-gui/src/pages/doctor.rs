// SPDX-License-Identifier: GPL-3.0-only
//! Doctor: every check of the setup, run on request (F-DOCTOR-01 to 03).
//!
//! The list of checks is `raul_core::checks::checks`, one pure function from the facts to the items, so the
//! Doctor cannot disagree with Home, Play or the sidebar badges. This page only runs the read-only `raul doctor`
//! job Home also uses, turns its report and the facts the window knows into a [`SetupState`], and draws the result
//! in the groups of `raul_core::checks::doctor_groups`.
//!
//! Three states: not run (what the Doctor does and Run all checks), running (the items reveal one after the other
//! as Not checked, Checking and a result, with Cancel) and results (the groups, each item with a tone tag and the
//! way to fix it: its page, as the check names it).

use super::settings::{Pending, failure_of, section_counted, start};
use super::{Fixture, Page, PageCx};
use crate::catalogue::ErrorText;
use crate::icons::Icon;
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui;
use raul_core::checks::{
    self, Area, Check, CheckId, GameState, Level, MissingMaster, SetupState, TtwState,
};

/// One gibibyte, as the storage check reads it.
const GIB: u64 = 1024 * 1024 * 1024;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::home::doctor_command;
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_service::dto::DoctorReport;
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    STATE_NOT_RUN = "Not run yet";
    STATE_CHECKING = "Checking {n} of {total}";
    STATE_ALL_GOOD = "All good";
    STATE_PROBLEM = "1 problem";
    STATE_PROBLEMS = "{n} problems";
    STATE_WARNING = "1 warning";
    STATE_WARNINGS = "{n} warnings";
    STATE_RAN = "Ran {ago}";
    AGO_NOW = "just now";
    AGO_MINUTES = "{n} min ago";
    AGO_HOURS = "{n} h ago";
    RUN = "Run all checks";
    RUN_AGAIN = "Run all checks again";
    CANCEL = "Cancel";
    NOT_CHECKED = "Not checked";
    CHECKING = "Checking…";
    FOUND = "Found";
    NOT_FOUND = "Not found";
    DAMAGED = "Damaged";
    SORTED = "Sorted";
    OUT_OF_ORDER = "{n} out of order";
    NOT_BUILT = "Not built";
    OUT_OF_DATE = "Out of date";
    NOT_TESTED = "Not tested yet";
    NOT_INSTALLED = "Not installed";
    INSTALLED = "Installed";
    UPDATE_AVAILABLE = "Update available";
    FIX_FIND_GAME = "Find the game…";
    FIX_FREE_SPACE = "Free up space…";
    FIX_REPAIR_ENGINE = "Repair engine";
    FIX_OPEN_SYSTEM = "Open System";
    FIX_SHOW_LOAD_ORDER = "Show load order";
    FIX_SORT = "Sort…";
    FIX_BUILD_LOD = "Build LOD";
    FIX_REBUILD_LOD = "Rebuild LOD";
    FIX_RUN_TEST = "Run stability test";
    FIX_INSTALL_TTW = "Install TTW…";
    NOTE_NO_READ = "The load order and the mods could not be read ({why}), so those items show what is known without it.";
    NOTE_NO_INSTANCE = "There is no Instance folder yet, so the load order and the mods were not read.";
    ITEM_GAME = "Game folder";
    ITEM_GAME_FILES = "Game files";
    ITEM_STORAGE = "Toolbox storage";
    ITEM_ENGINE = "Engine";
    ITEM_UPDATE = "Raul's Toolbox";
    ITEM_MODS = "Mods";
    ITEM_MASTERS = "Masters";
    ITEM_LOAD_ORDER = "Load order";
    ITEM_PLUGINS = "Plugin count";
    ITEM_SCRIPT = "Script extenders";
    ITEM_LOD = "LOD";
    ITEM_MOD_SETUP = "This version";
    ITEM_TTW = "Tale of Two Wastelands";
});

crate::errors!(ERRORS {
    DOCTOR_FAILED = (
        "The Doctor could not read the load order",
        "Nothing changed. The line below says why."
    );
});

/// How long each item stays at Checking before the next one is revealed.
const REVEAL_STEP: Duration = Duration::from_millis(120);
/// The profile the page names until the profiles are handed over.
const DEFAULT_PROFILE: &str = "Default";
const GROUP_IDS: [&str; 4] = [
    "doctor-game",
    "doctor-engine",
    "doctor-plugins",
    "doctor-setup",
];

/// What a run found.
#[derive(Debug, Clone)]
pub struct Findings {
    /// The facts the checks ran on.
    pub setup: SetupState,
    /// Why the load order could not be read, when it could not.
    pub note: Option<String>,
}

impl Findings {
    #[cfg(test)]
    fn default_setup() -> Findings {
        Findings {
            setup: SetupState::default(),
            note: None,
        }
    }
}

/// A run that is on its way.
#[derive(Debug)]
struct Running {
    /// The `raul doctor` job; `None` once it answered (or when there was no Instance to ask).
    job: Option<JobId>,
    /// What the job answered; `None` while it runs.
    found: Option<Findings>,
    /// How many items already show their result.
    revealed: usize,
    /// When the last item was revealed.
    last: Option<Instant>,
}

/// A finished run.
#[derive(Debug, Clone)]
struct Done {
    found: Findings,
    /// When the run ended; a fixture has none and always reads "just now", so its picture does not depend on the clock.
    at: Option<Instant>,
}

/// The Doctor page.
#[derive(Debug, Default)]
pub struct Doctor {
    running: Option<Running>,
    done: Option<Done>,
    pending: Pending<()>,
    profile: Option<String>,
    /// The header parts, refreshed every frame: the summary and the muted rest.
    shown: [String; 2],
    /// The items whose fact nobody has read: their row says "Not checked" after a run too, and their counts stay out
    /// of the header, instead of a healthy default being reported as a result.
    unknown: Vec<CheckId>,
}

impl Doctor {
    /// The page after a finished run of `found`, as a fixture shows it.
    pub fn with_results(found: Findings) -> Doctor {
        Doctor {
            done: Some(Done { found, at: None }),
            ..Doctor::default()
        }
    }

    /// The page in the middle of a run: the job has answered with `found` and `revealed` items show a result.
    pub fn with_run(found: Findings, revealed: usize) -> Doctor {
        Doctor {
            running: Some(Running {
                job: None,
                found: Some(found),
                revealed,
                // The reveal waits: a fixture shows the same picture every time.
                last: Some(Instant::now() + Duration::from_hours(1)),
            }),
            ..Doctor::default()
        }
    }

    /// The profile the page names.
    #[must_use]
    pub fn with_profile(mut self, name: &str) -> Doctor {
        self.profile = Some(name.to_owned());
        self
    }

    /// The header's coloured summary, and what is muted after it ("Ran just now · Hardcore"; empty before a run).
    fn summary(&self) -> (String, String) {
        if let Some(run) = &self.running {
            let total = run
                .found
                .as_ref()
                .map_or(listed(&SetupState::default()).len(), |f| {
                    listed(&f.setup).len()
                });
            return (
                STATE_CHECKING
                    .replace("{n}", &(run.revealed + 1).min(total).to_string())
                    .replace("{total}", &total.to_string()),
                String::new(),
            );
        }
        let Some(done) = &self.done else {
            return (STATE_NOT_RUN.to_owned(), String::new());
        };
        let (fails, warns) = counts(&self.known_items(&done.found));
        let mut parts = Vec::new();
        if fails > 0 {
            parts.push(if fails == 1 {
                STATE_PROBLEM.to_owned()
            } else {
                STATE_PROBLEMS.replace("{n}", &fails.to_string())
            });
        }
        if warns > 0 {
            parts.push(if warns == 1 {
                STATE_WARNING.to_owned()
            } else {
                STATE_WARNINGS.replace("{n}", &warns.to_string())
            });
        }
        if parts.is_empty() {
            // With items nobody read, "All good" would speak for them.
            parts.push(if self.unknown.is_empty() {
                STATE_ALL_GOOD.to_owned()
            } else {
                NOT_CHECKED.to_owned()
            });
        }
        let ran = STATE_RAN.replace(
            "{ago}",
            &ago(done.at.map_or(Duration::ZERO, |at| at.elapsed())),
        );
        (parts.join(", "), format!("{ran} · {}", self.profile_name()))
    }

    fn profile_name(&self) -> &str {
        self.profile.as_deref().unwrap_or(DEFAULT_PROFILE)
    }

    /// The items whose facts the window has: what the header and the sidebar count.
    fn known_items(&self, found: &Findings) -> Vec<Check> {
        listed(&found.setup)
            .into_iter()
            .filter(|c| !self.unknown.contains(&c.id))
            .collect()
    }

    /// Starts a run: the facts the window has, and the Doctor job when there is an Instance to read.
    fn run(&mut self, cx: &mut PageCx<'_>) {
        // What nobody in the window can read, this run: those items say "Not checked" rather than a healthy default.
        self.unknown = unknown_items(cx);
        let mut run = Running {
            job: None,
            found: None,
            revealed: 0,
            last: None,
        };
        if let Some(instance) = cx.shell.instance.clone() {
            match start(cx, &doctor_command(&instance)) {
                Ok(id) => {
                    self.pending.add((), id);
                    run.job = Some(id);
                }
                Err(e) => run.found = Some(known_facts(cx, Some(e.what.to_owned()))),
            }
        } else {
            run.found = Some(known_facts(cx, Some(NOTE_NO_INSTANCE.to_owned())));
        }
        self.running = Some(run);
    }

    /// Stops the run; an earlier result stays.
    fn cancel(&mut self, cx: &mut PageCx<'_>) {
        if let Some(job) = self.running.take().and_then(|r| r.job) {
            let _ = cx.jobs.cancel(job);
        }
        let _ = self.pending.finished(cx.jobs);
    }

    /// Takes the Doctor job's answer, and steps the reveal.
    fn advance(&mut self, cx: &mut PageCx<'_>) {
        for ((), result) in self.pending.finished(cx.jobs) {
            // The report fills the load order; the other items stay unknown where nobody read them.
            self.unknown = unknown_items(cx);
            let Some(run) = &mut self.running else {
                continue;
            };
            let mut found = known_facts(cx, None);
            match &result {
                Ok(out) => match serde_json::from_str::<DoctorReport>(out.stdout.trim()) {
                    Ok(report) => found.setup = with_report(found.setup, &report),
                    Err(_) => found.note = Some(failure_of(out)),
                },
                Err(why) => found.note = Some(why.clone()),
            }
            found.note = found.note.map(|why| NOTE_NO_READ.replace("{why}", &why));
            run.job = None;
            run.found = Some(found);
        }
        let Some(run) = &mut self.running else {
            return;
        };
        let Some(found) = &run.found else {
            return;
        };
        let total = listed(&found.setup).len();
        let now = Instant::now();
        if run
            .last
            .is_none_or(|t| now.duration_since(t) >= REVEAL_STEP)
        {
            run.revealed += 1;
            run.last = Some(now);
        }
        if run.revealed > total {
            let found = found.clone();
            self.running = None;
            self.done = Some(Done {
                found,
                at: Some(now),
            });
        } else if let Some(ctx) = &cx.repaint {
            ctx.request_repaint_after(REVEAL_STEP);
        }
    }
}

/// The facts the window knows without asking: the game folder and the engine version the top bar shows, and the mod
/// list and stability record that the Mods page and Home share. The rest of `SetupState` is left alone rather than
/// reported, because its defaults read as a healthy setup.
fn known_facts(cx: &PageCx<'_>, note: Option<String>) -> Findings {
    let setup = cx.shell.mod_setup.as_ref();
    let ttw = setup.map_or(TtwState::NotUsed, |s| {
        let added = s
            .mods
            .iter()
            .any(|(name, on)| *on && name == raul_ui_model::pages::home::TTW_MOD);
        if added {
            TtwState::Added
        } else if s.ttw {
            TtwState::NotAdded
        } else {
            TtwState::NotUsed
        }
    });
    // The stability record is Home's; the setup it is about is the Mods page's. Both are needed to say "Tested stable".
    let stable = setup
        .zip(cx.shell.stability.as_ref())
        .is_some_and(|(s, record)| record.is_known_stable(&raul_core::stability::signature(s)));
    Findings {
        setup: SetupState {
            game: if cx.shell.new_vegas.is_some() {
                GameState::Found
            } else {
                GameState::NotFound
            },
            engine_version: cx.shell.engine_version.clone(),
            ttw,
            stable,
            ..SetupState::default()
        },
        note,
    }
}

/// The items whose fact nobody in the window has read: the pages that own them read it, not the Doctor. Their row
/// says "Not checked" and they stay out of the header's counts, so a default is never shown as a result.
fn unknown_items(cx: &PageCx<'_>) -> Vec<CheckId> {
    let mut out = vec![
        CheckId::Storage,
        CheckId::Update,
        CheckId::Mods,
        CheckId::Lod,
        CheckId::GameFiles,
        CheckId::PluginCount,
    ];
    if cx.shell.engine_version.is_none() {
        out.push(CheckId::Engine);
    }
    // Without the Mods page's list there is no setup to call tested or untested, and no TTW fact either.
    if cx.shell.mod_setup.is_none() {
        out.push(CheckId::Ttw);
    }
    if cx.shell.mod_setup.is_none() || cx.shell.stability.is_none() {
        out.push(CheckId::ModSetup);
    }
    out
}

/// Puts what the Doctor's report says into `setup`, by the stable codes of its findings: a plugin whose master is
/// missing, and plugins out of order.
fn with_report(mut setup: SetupState, report: &DoctorReport) -> SetupState {
    setup.missing_masters.clear();
    setup.out_of_order = 0;
    for f in &report.findings {
        match f.code.as_str() {
            "loadorder.missing-master" => setup.missing_masters.push(MissingMaster {
                plugin: f.subject.clone(),
                master: None,
            }),
            "loadorder.differs-from-loot" | "loadorder.times-out-of-order" => {
                setup.out_of_order += 1;
            }
            _ => {}
        }
    }
    setup
}

/// The Doctor's items of `setup`: the checks its groups list, in their order.
fn listed(setup: &SetupState) -> Vec<Check> {
    checks::doctor_groups(&checks::checks(setup))
        .into_iter()
        .flat_map(|(_, items)| items.into_iter().cloned())
        .collect()
}

/// The name an item shows.
fn item_name(id: CheckId) -> &'static str {
    match id {
        CheckId::Game => ITEM_GAME,
        CheckId::GameFiles => ITEM_GAME_FILES,
        CheckId::Storage => ITEM_STORAGE,
        CheckId::Engine => ITEM_ENGINE,
        CheckId::Update => ITEM_UPDATE,
        CheckId::MissingMasters => ITEM_MASTERS,
        CheckId::LoadOrder => ITEM_LOAD_ORDER,
        CheckId::PluginCount => ITEM_PLUGINS,
        CheckId::ScriptExtenders => ITEM_SCRIPT,
        CheckId::Lod => ITEM_LOD,
        CheckId::ModSetup => ITEM_MOD_SETUP,
        CheckId::Ttw => ITEM_TTW,
        CheckId::Mods => ITEM_MODS,
    }
}

/// The text and tone of a check's result, in the words of the demo's Doctor.
fn outcome(check: &Check) -> (Tone, String) {
    let reason = check.reason.clone();
    match (check.id, check.level) {
        (CheckId::Update, _) if check.count > 0 => (Tone::Info, UPDATE_AVAILABLE.to_owned()),
        (CheckId::Game, Level::Ok) => (Tone::Ok, FOUND.to_owned()),
        (CheckId::Game, Level::Fail) => (Tone::Err, NOT_FOUND.to_owned()),
        (CheckId::GameFiles, Level::Ok) if reason == checks::GAME_FILES_NEED_GAME => {
            (Tone::Neutral, reason)
        }
        (CheckId::Engine, Level::Fail) => (Tone::Err, DAMAGED.to_owned()),
        (CheckId::LoadOrder, Level::Ok) => (Tone::Ok, SORTED.to_owned()),
        (CheckId::LoadOrder, level) => (
            tone_of_level(level),
            OUT_OF_ORDER.replace("{n}", &check.count.to_string()),
        ),
        (CheckId::Lod, Level::Warn) if reason == checks::LOD_NOT_BUILT => {
            (Tone::Warn, NOT_BUILT.to_owned())
        }
        (CheckId::Lod, Level::Warn) => (Tone::Warn, OUT_OF_DATE.to_owned()),
        (CheckId::ModSetup, Level::Warn) => (Tone::Warn, NOT_TESTED.to_owned()),
        (CheckId::Ttw, Level::Warn) => (Tone::Warn, NOT_INSTALLED.to_owned()),
        (CheckId::Ttw, Level::Ok) if reason == checks::TTW_ADDED => {
            (Tone::Ok, INSTALLED.to_owned())
        }
        (_, level) => (tone_of_level(level), reason),
    }
}

/// The tone of a check's level.
fn tone_of_level(level: Level) -> Tone {
    match level {
        Level::Ok => Tone::Ok,
        Level::Warn => Tone::Warn,
        Level::Fail => Tone::Err,
    }
}

/// The fix a check offers and the page it opens, when the check is not fine. The label is the demo's.
fn fix_of(check: &Check) -> Option<(&'static str, PageId)> {
    if check.level == Level::Ok && !(check.id == CheckId::Update && check.count > 0) {
        return None;
    }
    match check.id {
        CheckId::Game => Some((FIX_FIND_GAME, PageId::Settings)),
        CheckId::Storage => Some((FIX_FREE_SPACE, PageId::Settings)),
        CheckId::Engine => Some((FIX_REPAIR_ENGINE, PageId::Versions)),
        CheckId::Update => Some((FIX_OPEN_SYSTEM, PageId::Versions)),
        CheckId::MissingMasters => Some((FIX_SHOW_LOAD_ORDER, PageId::LoadOrder)),
        CheckId::LoadOrder => Some((FIX_SORT, PageId::LoadOrder)),
        CheckId::Lod if check.reason == checks::LOD_NOT_BUILT => Some((FIX_BUILD_LOD, PageId::Lod)),
        CheckId::Lod => Some((FIX_REBUILD_LOD, PageId::Lod)),
        CheckId::ModSetup => Some((FIX_RUN_TEST, PageId::Stability)),
        CheckId::Ttw => Some((FIX_INSTALL_TTW, PageId::Mods)),
        CheckId::GameFiles | CheckId::PluginCount | CheckId::ScriptExtenders | CheckId::Mods => {
            None
        }
    }
}

/// How long ago, in the words of the header.
fn ago(since: Duration) -> String {
    let minutes = since.as_secs() / 60;
    match minutes {
        0 => AGO_NOW.to_owned(),
        1..=59 => AGO_MINUTES.replace("{n}", &minutes.to_string()),
        _ => AGO_HOURS.replace("{n}", &(minutes / 60).to_string()),
    }
}

/// The tone of the header's status icon: problems are red, warnings orange, all good green.
fn tone_of(fails: usize, warns: usize) -> widgets::Tone {
    if fails > 0 {
        widgets::Tone::Err
    } else if warns > 0 {
        widgets::Tone::Warn
    } else {
        widgets::Tone::Ok
    }
}

/// How many problems and warnings `checks` hold.
fn counts(list: &[Check]) -> (usize, usize) {
    let of = |level| list.iter().filter(|c| c.level == level).count();
    (of(Level::Fail), of(Level::Warn))
}

impl Page for Doctor {
    fn view(&self) -> View {
        View::Page(PageId::Doctor)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_DOCTOR
    }

    fn state_line(&self) -> String {
        let (summary, ran) = self.summary();
        if ran.is_empty() {
            summary
        } else {
            format!("{summary} · {ran}")
        }
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        // The job's answer and the reveal are taken in whatever page is open, so the sidebar badge and the header are
        // right when the person comes back.
        self.advance(cx);
        let (summary, ran) = self.summary();
        self.shown = [summary, ran];
    }

    fn state_parts(&self) -> Vec<widgets::SubPart<'_>> {
        let [summary, ran] = &self.shown;
        if summary.is_empty() {
            return Vec::new();
        }
        let mut parts = vec![widgets::SubPart {
            text: summary,
            tone: self.state_tone(),
        }];
        if !ran.is_empty() {
            parts.push(widgets::SubPart {
                text: ran,
                tone: None,
            });
        }
        parts
    }

    fn state_tone(&self) -> Option<widgets::Tone> {
        if self.running.is_some() {
            return Some(widgets::Tone::Accent);
        }
        let done = self.done.as_ref()?;
        let (fails, warns) = counts(&self.known_items(&done.found));
        Some(tone_of(fails, warns))
    }

    fn attention(&self) -> Option<Attention> {
        let done = self.done.as_ref()?;
        let list: Vec<Check> = checks::checks(&done.found.setup)
            .into_iter()
            .filter(|c| !self.unknown.contains(&c.id))
            .collect();
        let badge = checks::badges(&list, true)
            .into_iter()
            .find(|b| b.area == Area::Doctor)?;
        Some(Attention {
            severity: match badge.level {
                Level::Fail => Severity::Problem,
                _ => Severity::Warning,
            },
            count: u32::try_from(badge.count).unwrap_or(u32::MAX),
        })
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.running.is_some() {
            if widgets::bar_button(ui, true, ButtonKind::Ghost, None, CANCEL).clicked() {
                self.cancel(cx);
            }
        } else {
            let label = if self.done.is_some() { RUN_AGAIN } else { RUN };
            if widgets::bar_button(ui, true, ButtonKind::Primary, Some(Icon::Refresh), label)
                .clicked()
            {
                self.run(cx);
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The job's answer and the reveal are taken in `background`, so they are right whichever page is open.
        let unknown = &self.unknown;
        // What the groups show: a finished run, the run that is on its way (items past the reveal are not checked
        // yet), or, before any run, the list as it stands with nothing checked.
        let (found, revealed): (Findings, usize) = match (&self.running, &self.done) {
            (Some(run), _) => (
                run.found.clone().unwrap_or(Findings {
                    setup: SetupState::default(),
                    note: None,
                }),
                run.revealed,
            ),
            (None, Some(done)) => (done.found.clone(), usize::MAX),
            (None, None) => (
                Findings {
                    setup: SetupState::default(),
                    note: None,
                },
                0,
            ),
        };
        let running = self.running.is_some();
        let list = checks::checks(&found.setup);
        if let Some(note) = &found.note
            && self.running.is_none()
        {
            let t = *cx.tokens;
            crate::blocks::text_lines(ui, &t, &[note.as_str()]);
        }
        let mut index = 0;
        for (n, (_, items)) in checks::doctor_groups(&list).into_iter().enumerate() {
            let first = index;
            index += items.len();
            section_counted(ui, GROUP_IDS[n], GROUP_TITLES[n], Some(items.len()), |ui| {
                for (i, check) in items.iter().enumerate() {
                    let position = first + i;
                    let shown = if position < revealed && !unknown.contains(&check.id) {
                        Shown::Result
                    } else if position < revealed {
                        // The run is over but this fact was never read: a result would be a guess.
                        Shown::Pending(false)
                    } else {
                        Shown::Pending(running && position == revealed)
                    };
                    if let Some(page) = item_row(ui, check, shown) {
                        cx.shell.go_to = Some(View::Page(page));
                    }
                }
            });
        }
    }

    fn restore(&mut self, state: &crate::store::AppState) {
        self.profile = state
            .shared
            .profiles
            .as_ref()
            .map(|p| p.active().name.clone());
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// What an item row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// Its result and its fix.
    Result,
    /// Not checked yet; `true` when it is the one being checked.
    Pending(bool),
}

/// The demo's names of the four groups, in the order of `raul_core::checks::doctor_groups`.
const GROUP_TITLES: [&str; 4] = [
    "Game and storage",
    "Engine and Toolbox",
    "Mods and plugins",
    "This profile",
];

/// One item: its name, the tone tag and, for a result that is not fine, the fix. Returns the page the fix opens
/// when it was pressed.
fn item_row(ui: &mut egui::Ui, check: &Check, shown: Shown) -> Option<PageId> {
    let mut go = None;
    Row {
        title: item_name(check.id),
        sub: None,
        selected: false,
    }
    .show(ui, |ui| match shown {
        Shown::Pending(true) => {
            widgets::status_text(ui, Tone::Accent, CHECKING);
        }
        Shown::Pending(false) => {
            widgets::status_text(ui, Tone::Neutral, NOT_CHECKED);
        }
        Shown::Result => {
            // Right to left: the fix is the rightmost, the tag sits left of it.
            let fix = fix_of(check);
            if let Some((label, page)) = fix {
                let kind = if check.level == Level::Fail {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                if widgets::small_button(ui, kind, label).clicked() {
                    go = Some(page);
                }
            }
            let (tone, text) = outcome(check);
            widgets::status_text(ui, tone, &text);
        }
    });
    go
}

/// The Doctor's page in each state.
pub fn fixtures() -> Vec<Fixture> {
    let healthy = Findings {
        setup: SetupState::default(),
        note: None,
    };
    let problems = Findings {
        setup: SetupState {
            storage_free_bytes: Some(11 * 1024 * 1024 * 1024),
            missing_masters: vec![MissingMaster {
                plugin: "Companion.esp".into(),
                master: Some("DeadMoney.esm".into()),
            }],
            out_of_order: 3,
            plugin_count: 240,
            update_available: true,
            lod: checks::LodState::StaleMods,
            stable: false,
            ..SetupState::default()
        },
        note: None,
    };
    // The demo's Hardcore profile: storage low, the LOD out of date and the setup not tested yet, so three warnings.
    let demo = Findings {
        setup: SetupState {
            storage_free_bytes: Some(11 * GIB),
            engine_version: Some("0.24.0".into()),
            toolbox_version: Some("0.6.0".into()),
            toolbox_newest: Some("0.6.0".into()),
            ttw: TtwState::Added,
            plugin_count: 23,
            lod: checks::LodState::StaleMods,
            stable: false,
            ..SetupState::default()
        },
        note: None,
    };
    vec![
        Fixture::new("not-run", Doctor::default().with_profile("Hardcore")),
        Fixture::new(
            "demo-running",
            Doctor::with_run(demo.clone(), 6).with_profile("Hardcore"),
        ),
        Fixture::new(
            "demo-results",
            Doctor::with_results(demo).with_profile("Hardcore"),
        ),
        Fixture::new(
            "running",
            Doctor::with_run(problems.clone(), 6).with_profile("Hardcore"),
        ),
        Fixture::new(
            "all-good",
            Doctor::with_results(healthy).with_profile("Hardcore"),
        ),
        Fixture::new(
            "results",
            Doctor::with_results(problems).with_profile("Hardcore"),
        ),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_header_icon_is_red_for_problems_orange_for_warnings_and_green_when_all_good() {
        assert_eq!(tone_of(1, 5), widgets::Tone::Err);
        assert_eq!(tone_of(0, 2), widgets::Tone::Warn);
        assert_eq!(tone_of(0, 0), widgets::Tone::Ok);
    }

    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_ui_service::{Exec, Output};
    use std::sync::Arc;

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

    fn harness(name: &str) -> Harness<'static, App> {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Quiet)));
        Harness::builder()
            .with_size([1280.0, 2400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    fn total() -> usize {
        listed(&SetupState::default()).len()
    }

    #[test]
    fn not_run_checks_nothing_and_has_no_intro_text() {
        let mut h = harness("not-run");
        h.run_steps(3);
        assert!(h.query_by_label_contains("It only reads").is_none());
        assert!(h.query_by_label("Game and storage").is_some());
        assert!(h.query_by_label(RUN).is_some());
        assert!(h.query_by_label(CANCEL).is_none());
        assert_eq!(h.query_all_by_label(NOT_CHECKED).count(), total());
        assert!(h.query_all_by_label(FOUND).next().is_none());
        assert!(h.query_by_label(STATE_NOT_RUN).is_some());
    }

    #[test]
    fn running_reveals_items_in_turn_and_offers_cancel() {
        let mut h = harness("running");
        h.run_steps(2);
        assert!(h.query_by_label(CANCEL).is_some());
        assert!(h.query_by_label(RUN).is_none());
        assert_eq!(h.query_all_by_label(CHECKING).count(), 1);
        assert_eq!(h.query_all_by_label(NOT_CHECKED).count(), total() - 7);
        assert!(h.query_all_by_label("Found").next().is_some());
        assert!(h.query_by_label("Checking 7 of 12").is_some());
    }

    #[test]
    fn results_show_tones_and_a_fix_for_every_item_that_is_not_fine() {
        let mut h = harness("results");
        h.run_steps(2);
        assert!(h.query_by_label(RUN_AGAIN).is_some());
        assert_eq!(h.query_all_by_label(NOT_CHECKED).count(), 0);
        assert!(
            h.query_by_label("Companion.esp needs DeadMoney.esm")
                .is_some()
        );
        assert!(h.query_by_label("3 out of order").is_some());
        assert!(h.query_by_label("240 of 255").is_some());
        assert!(h.query_by_label(UPDATE_AVAILABLE).is_some());
        for fix in [
            FIX_SHOW_LOAD_ORDER,
            FIX_OPEN_SYSTEM,
            FIX_REBUILD_LOD,
            FIX_SORT,
        ] {
            assert!(h.query_all_by_label(fix).next().is_some(), "{fix}");
        }
        assert!(h.query_by_label("1 problem, 5 warnings").is_some());
        assert!(h.query_by_label("Ran just now · Hardcore").is_some());
        h.get_by_label(FIX_SHOW_LOAD_ORDER).click();
        h.run_steps(3);
        assert_eq!(h.state().view(), View::Page(PageId::LoadOrder));
    }

    #[test]
    fn each_group_header_shows_how_many_items_it_holds() {
        let mut h = harness("results");
        h.run_steps(2);
        let list = checks::checks(&Findings::default_setup().setup);
        for (_, items) in checks::doctor_groups(&list) {
            assert!(
                h.query_all_by_label(&items.len().to_string())
                    .next()
                    .is_some(),
                "{}",
                items.len()
            );
        }
    }

    #[test]
    fn a_healthy_setup_has_no_fix_and_says_all_good() {
        let mut h = harness("all-good");
        h.run_steps(2);
        assert!(h.query_all_by_label(FIX_OPEN_SYSTEM).next().is_none());
        assert!(h.query_all_by_label("Go to Settings").next().is_none());
        assert!(h.query_by_label_contains(STATE_ALL_GOOD).is_some());
    }

    #[test]
    fn running_from_the_page_reveals_everything_and_ends_in_results() {
        let mut h = harness("not-run");
        h.run_steps(2);
        h.get_by_label(RUN).click();
        h.run_steps(2);
        assert!(h.query_by_label(CANCEL).is_some());
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label(RUN_AGAIN).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        assert!(h.query_by_label(RUN_AGAIN).is_some(), "the run finished");
        // The facts nobody in the window read say so, instead of a healthy default standing in for them.
        assert!(
            h.query_all_by_label(NOT_CHECKED).count() > 0,
            "the items nobody read say Not checked"
        );
        assert!(
            h.query_all_by_label("0 of 255").next().is_none(),
            "the plugin count is not reported as 0 of 255"
        );
        // No Instance folder: the game folder is not set either, so that item fails and says where to fix it.
        assert!(h.query_by_label(NOT_FOUND).is_some());
        assert!(h.query_by_label(FIX_FIND_GAME).is_some());
    }

    #[test]
    fn cancel_stops_the_run_and_keeps_an_earlier_result() {
        let mut page = Doctor::with_results(Findings {
            setup: SetupState::default(),
            note: None,
        });
        page.running = Some(Running {
            job: None,
            found: None,
            revealed: 0,
            last: None,
        });
        assert!(page.state_line().starts_with("Checking 1 of"));
        page.running = None;
        assert!(page.state_line().starts_with(STATE_ALL_GOOD));
    }

    #[test]
    fn the_report_fills_masters_and_order_by_code() {
        let report: DoctorReport = serde_json::from_str(
            r#"{"base":"/g","summary":{"info":0,"warnings":1,"errors":1},"findings":[
            {"code":"loadorder.missing-master","severity":"error","subject":"A.esp","message":"m"},
            {"code":"loadorder.times-out-of-order","severity":"warning","subject":"B.esp","message":"m"},
            {"code":"other.thing","severity":"info","subject":"C","message":"m"}]}"#,
        )
        .unwrap();
        let setup = with_report(SetupState::default(), &report);
        assert_eq!(setup.missing_masters.len(), 1);
        assert_eq!(setup.out_of_order, 1);
        let list = checks::checks(&setup);
        let fail = list
            .iter()
            .find(|c| c.id == CheckId::MissingMasters)
            .unwrap();
        assert_eq!(fix_of(fail), Some((FIX_SHOW_LOAD_ORDER, PageId::LoadOrder)));
    }

    /// The sidebar item's rectangle, so a count drawn inside it is the page's own badge.
    fn doctor_item(h: &Harness<'_, App>) -> egui::Rect {
        h.query_all_by_label(crate::catalogue::PAGE_DOCTOR)
            .map(|node| node.rect())
            .find(|rect| rect.right() < 260.0)
            .expect("the Doctor item is in the sidebar")
    }

    /// Whether an attention dot (a warning or a problem) is drawn inside the sidebar item `item`.
    fn has_badge(h: &Harness<'_, App>, item: egui::Rect) -> bool {
        use egui_kittest::kittest::NodeT;
        h.query_all_by_role(egui::accesskit::Role::Image).any(|n| {
            let words = n.accesskit_node().label().unwrap_or_default();
            (words.contains("warning") || words.contains("problem")) && item.contains_rect(n.rect())
        })
    }

    #[test]
    fn the_sidebar_badge_updates_while_another_page_is_shown() {
        let mut h = harness("not-run");
        h.run_steps(2);
        h.get_by_label(RUN).click();
        h.run_steps(2);
        h.state_mut().open(View::Page(PageId::Settings));
        assert_eq!(h.state().view(), View::Page(PageId::Settings));
        let item = doctor_item(&h);
        assert!(!has_badge(&h, item), "nothing is known before the run ends");
        for _ in 0..200 {
            h.run_steps(2);
            if has_badge(&h, item) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            has_badge(&h, item),
            "the Doctor's badge never came while Settings was on screen"
        );
        assert_eq!(h.state().view(), View::Page(PageId::Settings));
    }

    #[test]
    fn the_sidebar_badge_follows_the_results() {
        let results = fixtures()
            .into_iter()
            .find(|f| f.name == "results")
            .unwrap();
        let attention = results.page.attention().unwrap();
        assert_eq!(attention.severity, Severity::Problem);
        let good = fixtures()
            .into_iter()
            .find(|f| f.name == "all-good")
            .unwrap();
        assert!(good.page.attention().is_none());
        let none = fixtures()
            .into_iter()
            .find(|f| f.name == "not-run")
            .unwrap();
        assert!(none.page.attention().is_none());
    }

    fn item(id: CheckId, level: Level, count: usize, reason: &str) -> Check {
        Check {
            id,
            area: Area::Doctor,
            level,
            count,
            reason: reason.into(),
        }
    }

    #[test]
    fn each_result_reads_in_the_demos_words() {
        let word = |c: Check| outcome(&c);
        assert_eq!(
            word(item(CheckId::Game, Level::Ok, 0, "Found")),
            (Tone::Ok, FOUND.into())
        );
        assert_eq!(
            word(item(CheckId::Game, Level::Fail, 1, "x")),
            (Tone::Err, NOT_FOUND.into())
        );
        let needs_game = item(
            CheckId::GameFiles,
            Level::Ok,
            0,
            checks::GAME_FILES_NEED_GAME,
        );
        assert_eq!(
            word(needs_game),
            (Tone::Neutral, checks::GAME_FILES_NEED_GAME.into())
        );
        assert_eq!(
            word(item(
                CheckId::GameFiles,
                Level::Fail,
                1,
                "2 game files changed"
            )),
            (Tone::Err, "2 game files changed".into())
        );
        assert_eq!(
            word(item(
                CheckId::Engine,
                Level::Fail,
                1,
                "3 engine files changed"
            )),
            (Tone::Err, DAMAGED.into())
        );
        assert_eq!(
            word(item(CheckId::Engine, Level::Ok, 0, "0.24.0 · OK")),
            (Tone::Ok, "0.24.0 · OK".into())
        );
        assert_eq!(
            word(item(CheckId::LoadOrder, Level::Ok, 0, "OK")),
            (Tone::Ok, SORTED.into())
        );
        assert_eq!(
            word(item(CheckId::LoadOrder, Level::Warn, 4, "Not sorted")),
            (Tone::Warn, "4 out of order".into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Warn, 1, checks::LOD_NOT_BUILT)),
            (Tone::Warn, NOT_BUILT.into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Warn, 1, "Quality changed")),
            (Tone::Warn, OUT_OF_DATE.into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Ok, 0, "Up to date")),
            (Tone::Ok, "Up to date".into())
        );
        assert_eq!(
            word(item(CheckId::ModSetup, Level::Warn, 1, "x")),
            (Tone::Warn, NOT_TESTED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Warn, 1, "This profile uses TTW")),
            (Tone::Warn, NOT_INSTALLED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Ok, 0, checks::TTW_ADDED)),
            (Tone::Ok, INSTALLED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Ok, 0, "Not used")),
            (Tone::Ok, "Not used".into())
        );
        assert_eq!(
            word(item(CheckId::Update, Level::Ok, 1, "Update available")),
            (Tone::Info, UPDATE_AVAILABLE.into())
        );
        assert_eq!(
            word(item(CheckId::Storage, Level::Warn, 1, "11 GB free")),
            (Tone::Warn, "11 GB free".into())
        );
        assert_eq!(
            word(item(CheckId::ScriptExtenders, Level::Fail, 1, "Not found")),
            (Tone::Err, "Not found".into())
        );
    }

    #[test]
    fn each_fix_opens_the_page_the_demo_names() {
        let fix = |c: Check| fix_of(&c);
        let warn = |id, reason: &str| item(id, Level::Warn, 1, reason);
        assert_eq!(
            fix(item(CheckId::Game, Level::Fail, 1, "")),
            Some((FIX_FIND_GAME, PageId::Settings))
        );
        assert_eq!(
            fix(warn(CheckId::Storage, "11 GB free")),
            Some((FIX_FREE_SPACE, PageId::Settings))
        );
        assert_eq!(
            fix(item(CheckId::Engine, Level::Fail, 1, "")),
            Some((FIX_REPAIR_ENGINE, PageId::Versions))
        );
        assert_eq!(
            fix(item(CheckId::Update, Level::Ok, 1, "")),
            Some((FIX_OPEN_SYSTEM, PageId::Versions))
        );
        assert_eq!(
            fix(item(CheckId::MissingMasters, Level::Fail, 1, "")),
            Some((FIX_SHOW_LOAD_ORDER, PageId::LoadOrder))
        );
        assert_eq!(
            fix(warn(CheckId::LoadOrder, "")),
            Some((FIX_SORT, PageId::LoadOrder))
        );
        assert_eq!(
            fix(warn(CheckId::Lod, checks::LOD_NOT_BUILT)),
            Some((FIX_BUILD_LOD, PageId::Lod))
        );
        assert_eq!(
            fix(warn(CheckId::Lod, "Quality changed")),
            Some((FIX_REBUILD_LOD, PageId::Lod))
        );
        assert_eq!(
            fix(warn(CheckId::ModSetup, "")),
            Some((FIX_RUN_TEST, PageId::Stability))
        );
        assert_eq!(
            fix(warn(CheckId::Ttw, "")),
            Some((FIX_INSTALL_TTW, PageId::Mods))
        );
        assert_eq!(fix(warn(CheckId::PluginCount, "")), None);
        assert_eq!(fix(item(CheckId::GameFiles, Level::Fail, 1, "")), None);
        assert_eq!(
            fix(item(CheckId::ScriptExtenders, Level::Fail, 1, "")),
            None
        );
        assert_eq!(fix(item(CheckId::Storage, Level::Ok, 0, "OK")), None);
        assert_eq!(fix(warn(CheckId::Mods, "")), None);
    }

    #[test]
    fn the_demo_results_read_three_warnings_and_the_running_one_seven_of_twelve() {
        use egui_kittest::kittest::NodeT;
        let mut h = harness("demo-results");
        h.run_steps(2);
        // The page's own line; the sidebar's dot says the same of the Doctor item.
        assert!(
            h.query_all_by_label("3 warnings")
                .any(|n| n.accesskit_node().role() != egui::accesskit::Role::Image)
        );
        assert!(h.query_by_label("0.24.0 · OK").is_some());
        assert!(h.query_by_label("0.6.0 · newest").is_some());
        assert!(h.query_by_label("11 GB free").is_some());
        assert!(h.query_by_label(FIX_FREE_SPACE).is_some());
        assert!(h.query_by_label("Game files").is_some());
        assert!(h.query_by_label("Script extenders").is_some());
        assert!(h.query_by_label("This version").is_some());
        assert!(h.query_by_label(NOT_TESTED).is_some());
        assert!(h.query_by_label("Ran just now · Hardcore").is_some());
        let mut running = harness("demo-running");
        running.run_steps(2);
        assert!(running.query_by_label("Checking 7 of 12").is_some());
        assert_eq!(running.query_all_by_label(CHECKING).count(), 1);
        assert_eq!(running.query_all_by_label(NOT_CHECKED).count(), total() - 7);
        assert!(running.query_by_label(CANCEL).is_some());
    }

    #[test]
    fn the_facts_the_window_has_are_read_from_it_and_the_rest_say_not_checked() {
        use raul_core::stability::{Setup, Stability};
        let tokens = crate::theme::Display::default().tokens();
        let mut shell = crate::pages::ShellState::default();
        let mut jobs = Jobs::new(Arc::new(Quiet));
        shell.new_vegas = Some("/games/nv".to_owned());
        shell.engine_version = Some("0.24.0".to_owned());
        // The Mods page read a list with one mod on, and Home has no stability record for it.
        shell.mod_setup = Some(Setup {
            mods: vec![("Alpha".to_owned(), true)],
            plugins: Vec::new(),
            ttw: false,
        });
        shell.stability = Some(Stability::default());
        let cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut crate::dialog::Dialogs::default(),
            jobs: &mut jobs,
            repaint: None,
        };
        let found = known_facts(&cx, None);
        assert_eq!(found.setup.game, GameState::Found);
        assert_eq!(found.setup.engine_version.as_deref(), Some("0.24.0"));
        assert!(
            !found.setup.stable,
            "a setup with no passed test is not reported as tested stable"
        );
        let unknown = unknown_items(&cx);
        assert!(
            unknown.contains(&CheckId::PluginCount),
            "the plugin count is the load order's, not the Doctor's"
        );
        assert!(unknown.contains(&CheckId::Lod), "the LOD is its own page's");
        assert!(
            !unknown.contains(&CheckId::Engine),
            "the top bar named the engine version"
        );
        assert!(
            !unknown.contains(&CheckId::ModSetup),
            "Home's record answers whether the setup was tested"
        );
    }

    #[test]
    fn ago_counts_minutes_and_hours() {
        assert_eq!(ago(Duration::from_secs(5)), AGO_NOW);
        assert_eq!(ago(Duration::from_mins(5)), "5 min ago");
        assert_eq!(ago(Duration::from_hours(3)), "3 h ago");
    }
}
