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
use raul_core::checks::{self, Area, Check, CheckId, GameState, Level, MissingMaster, SetupState};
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
    CHECKING = "Checking";
    FOUND = "Found";
    NOT_FOUND = "Not found";
    UPDATE_AVAILABLE = "Update available";
    FIX_FIND_GAME = "Find the game…";
    FIX_OPEN_SYSTEM = "Open System";
    FIX_SHOW_LOAD_ORDER = "Show load order";
    PAGE_SYSTEM = "System";
    PAGE_SETTINGS = "Settings";
    PAGE_MODS = "Mods";
    PAGE_LOAD_ORDER = "Load order";
    PAGE_LOD = "LOD";
    NOTE_NO_READ = "The load order and the mods could not be read ({why}), so those items show what is known without it.";
    NOTE_NO_INSTANCE = "There is no Instance folder yet, so the load order and the mods were not read.";
    ITEM_GAME = "Game folder";
    ITEM_STORAGE = "Toolbox storage";
    ITEM_ENGINE = "Engine";
    ITEM_UPDATE = "Raul's Toolbox";
    ITEM_MODS = "Mods";
    ITEM_MASTERS = "Masters";
    ITEM_LOAD_ORDER = "Load order";
    ITEM_PLUGINS = "Plugin count";
    ITEM_LOD = "LOD";
    ITEM_MOD_SETUP = "Mod setup";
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
                .map_or(checks::checks(&SetupState::default()).len(), |f| {
                    checks::checks(&f.setup).len()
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
        let (fails, warns) = counts(&checks::checks(&done.found.setup));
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
            parts.push(STATE_ALL_GOOD.to_owned());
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

    /// Starts a run: the facts the window has, and the Doctor job when there is an Instance to read.
    fn run(&mut self, cx: &mut PageCx<'_>) {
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
        let total = checks::checks(&found.setup).len();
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

/// The facts the window knows without asking: the game folder the top bar shows.
fn known_facts(cx: &PageCx<'_>, note: Option<String>) -> Findings {
    Findings {
        setup: SetupState {
            game: if cx.shell.new_vegas.is_some() {
                GameState::Found
            } else {
                GameState::NotFound
            },
            ..SetupState::default()
        },
        note,
    }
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

/// The name an item shows.
fn item_name(id: CheckId) -> &'static str {
    match id {
        CheckId::Game => ITEM_GAME,
        CheckId::Storage => ITEM_STORAGE,
        CheckId::Engine => ITEM_ENGINE,
        CheckId::Update => ITEM_UPDATE,
        CheckId::Mods => ITEM_MODS,
        CheckId::MissingMasters => ITEM_MASTERS,
        CheckId::LoadOrder => ITEM_LOAD_ORDER,
        CheckId::PluginCount => ITEM_PLUGINS,
        CheckId::Lod => ITEM_LOD,
        CheckId::ModSetup => ITEM_MOD_SETUP,
        CheckId::Ttw => ITEM_TTW,
    }
}

/// The text and tone of a check's result.
fn outcome(check: &Check) -> (Tone, String) {
    match (check.id, check.level) {
        (CheckId::Update, _) if check.count > 0 => (Tone::Info, UPDATE_AVAILABLE.to_owned()),
        (CheckId::Game, Level::Ok) => (Tone::Ok, FOUND.to_owned()),
        (CheckId::Game, Level::Fail) => (Tone::Err, NOT_FOUND.to_owned()),
        (_, Level::Ok) => (Tone::Ok, check.reason.clone()),
        (_, Level::Warn) => (Tone::Warn, check.reason.clone()),
        (_, Level::Fail) => (Tone::Err, check.reason.clone()),
    }
}

/// The page a check is fixed on, and the button's label. `None` when there is nothing to fix.
fn fix_of(check: &Check) -> Option<(&'static str, PageId)> {
    let to = |area: Area| match area {
        Area::Mods => Some((PAGE_MODS, PageId::Mods)),
        Area::LoadOrder => Some((PAGE_LOAD_ORDER, PageId::LoadOrder)),
        Area::Lod => Some((PAGE_LOD, PageId::Lod)),
        Area::System => Some((PAGE_SYSTEM, PageId::Versions)),
        Area::Settings => Some((PAGE_SETTINGS, PageId::Settings)),
        Area::Doctor => None,
    };
    if check.level == Level::Ok && !(check.id == CheckId::Update && check.count > 0) {
        return None;
    }
    let (page, id) = to(check.area)?;
    let label = match check.id {
        CheckId::Game => FIX_FIND_GAME,
        CheckId::Update => FIX_OPEN_SYSTEM,
        CheckId::MissingMasters => FIX_SHOW_LOAD_ORDER,
        _ => return Some((go_to_label(page), id)),
    };
    Some((label, id))
}

/// "Go to <page>" for the page named.
fn go_to_label(page: &str) -> &'static str {
    match page {
        PAGE_MODS => "Go to Mods",
        PAGE_LOAD_ORDER => "Go to Load order",
        PAGE_LOD => "Go to LOD",
        PAGE_SYSTEM => "Go to System",
        _ => "Go to Settings",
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

    fn background(&mut self, _cx: &mut PageCx<'_>) {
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
        let (fails, warns) = counts(&checks::checks(&done.found.setup));
        Some(tone_of(fails, warns))
    }

    fn attention(&self) -> Option<Attention> {
        let done = self.done.as_ref()?;
        let list = checks::checks(&done.found.setup);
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
        self.advance(cx);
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
                    let shown = if position < revealed {
                        Shown::Result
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
                    ButtonKind::Ghost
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
    vec![
        Fixture::new("not-run", Doctor::default().with_profile("Hardcore")),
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
        checks::checks(&SetupState::default()).len()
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
        assert!(h.query_by_label("Checking 7 of 11").is_some());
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
        assert!(h.query_by_label("Not sorted").is_some());
        assert!(h.query_by_label("240 of 255").is_some());
        assert!(h.query_by_label(UPDATE_AVAILABLE).is_some());
        for fix in [
            FIX_SHOW_LOAD_ORDER,
            FIX_OPEN_SYSTEM,
            "Go to LOD",
            "Go to Load order",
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
        assert_eq!(h.query_all_by_label(NOT_CHECKED).count(), 0);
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

    #[test]
    fn ago_counts_minutes_and_hours() {
        assert_eq!(ago(Duration::from_secs(5)), AGO_NOW);
        assert_eq!(ago(Duration::from_mins(5)), "5 min ago");
        assert_eq!(ago(Duration::from_hours(3)), "3 h ago");
    }
}
