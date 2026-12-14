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

mod slots;
mod view;

use self::view::{Act, Inputs, Phase, Snapshot, listed};
use super::settings::{Pending, failure_of, start};
use super::{Fixture, Page, PageCx};
use crate::catalogue::ErrorText;
use eframe::egui;
use raul_core::checks::{
    self, Area, CheckId, GameState, Level, MissingMaster, SetupState, TtwState,
};

/// One gibibyte, as the storage check reads it.
const GIB: u64 = 1024 * 1024 * 1024;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::home::doctor_command;
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_service::dto::DoctorReport;
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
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
    RUN_AGAIN = "Run again";
    EMPTY_TEXT = "Run the checks to see how your setup is doing";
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

/// What a run found.
#[derive(Debug, Clone)]
pub struct Findings {
    /// The facts the checks ran on.
    pub setup: SetupState,
    /// Why the load order could not be read, when it could not.
    pub note: Option<String>,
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

    fn profile_name(&self) -> &str {
        self.profile.as_deref().unwrap_or(DEFAULT_PROFILE)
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

impl Doctor {
    /// What the person sees now: the page in the phase it is in.
    fn snapshot(&self) -> Snapshot {
        let phase = match (&self.running, &self.done) {
            (Some(run), _) => Phase::Running {
                found: run.found.as_ref(),
                revealed: run.revealed,
            },
            (None, Some(done)) => Phase::Done {
                found: &done.found,
                since: done.at.map_or(Duration::ZERO, |at| at.elapsed()),
            },
            (None, None) => Phase::Fresh,
        };
        view::snapshot(&Inputs {
            phase,
            unknown: &self.unknown,
            profile: self.profile_name(),
        })
    }

    /// Does what the person did.
    fn apply(&mut self, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Run => self.run(cx),
                Act::Cancel => self.cancel(cx),
                Act::Fix(page) => cx.shell.go_to = Some(View::Page(page)),
            }
        }
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Doctor,
    cx: &'a mut PageCx<'b>,
    snap: Snapshot,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let acts = slots::Acts::default();
        ui.push_id("doctor-bar", |ui| slots::bar(ui, &self.snap, &acts));
        self.page.apply(self.cx, acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let acts = slots::Acts::default();
        slots::body(ui, &self.snap, &acts);
        self.page.apply(self.cx, acts.take());
    }

    fn over(&mut self, _ui: &mut egui::Ui) {}
}

impl Page for Doctor {
    fn view(&self) -> View {
        View::Page(PageId::Doctor)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_DOCTOR
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        // The job's answer and the reveal are taken in whatever page is open, so the sidebar badge and the bar are
        // right when the person comes back.
        self.advance(cx);
    }

    fn attention(&self) -> Option<Attention> {
        let done = self.done.as_ref()?;
        let list: Vec<checks::Check> = checks::checks(&done.found.setup)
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

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        let snap = self.snapshot();
        Some(crate::shell::frame::show(
            ui,
            shell,
            &mut Slots {
                page: self,
                cx,
                snap,
            },
        ))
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
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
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

    /// Whether the page itself says `text`: the sidebar's dot says the same of the Doctor item, as an image.
    fn says(h: &Harness<'_, App>, text: &str) -> bool {
        h.query_all_by_label(text)
            .any(|n| n.accesskit_node().role() != egui::accesskit::Role::Image)
    }

    fn total() -> usize {
        listed(&SetupState::default()).len()
    }

    #[test]
    fn not_run_says_what_a_run_checks_and_offers_to_run_all_checks() {
        let mut h = harness("not-run");
        h.run_steps(3);
        assert!(h.query_by_label(EMPTY_TEXT).is_some());
        let node = h.get_by_label(EMPTY_TEXT);
        let described = node.accesskit_node().description().unwrap_or_default();
        assert!(described.starts_with(ITEM_GAME), "{described}");
        assert_eq!(described.split(" · ").count(), total());
        assert!(h.query_by_label(RUN).is_some());
        assert!(h.query_by_label(RUN_AGAIN).is_none());
        assert!(h.query_by_label(CANCEL).is_none());
        assert!(h.query_all_by_label(NOT_CHECKED).next().is_none());
        assert!(h.query_all_by_label(FOUND).next().is_none());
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
    fn results_show_a_state_and_a_fix_for_every_item_that_is_not_fine() {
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
        assert!(says(&h, "1 problem"));
        assert!(says(&h, "5 warnings"));
        assert!(h.query_by_label("Ran just now · Hardcore").is_some());
        h.get_by_label(FIX_SHOW_LOAD_ORDER).click();
        h.run_steps(3);
        assert_eq!(h.state().view(), View::Page(PageId::LoadOrder));
    }

    #[test]
    fn a_narrow_window_keeps_every_fix_and_state_and_leaves_out_the_note() {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "results")
            .unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Quiet)));
        let mut h = Harness::builder()
            .with_size([402.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(h.query_by_label(FIX_SORT).is_some());
        assert!(h.query_by_label("3 out of order").is_some());
        assert!(says(&h, "1 problem"));
        assert!(h.query_by_label("Ran just now · Hardcore").is_none());
    }

    #[test]
    fn a_healthy_setup_has_no_fix_and_says_all_good() {
        let mut h = harness("all-good");
        h.run_steps(2);
        assert!(h.query_all_by_label(FIX_OPEN_SYSTEM).next().is_none());
        assert!(h.query_all_by_label(FIX_FIND_GAME).next().is_none());
        assert!(h.query_by_label_contains(STATE_ALL_GOOD).is_some());
    }

    #[test]
    fn running_from_the_page_reveals_everything_and_ends_in_results() {
        let mut h = harness("not-run");
        h.run_steps(2);
        h.get_by_label(RUN).click();
        h.run_steps(2);
        assert!(h.query_by_label(CANCEL).is_some());
        let deadline = Instant::now() + Duration::from_secs(20);
        while h.query_by_label(RUN_AGAIN).is_none() && Instant::now() < deadline {
            h.run_steps(2);
            std::thread::sleep(Duration::from_millis(15));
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
        let mut h = harness("running");
        h.run_steps(2);
        h.get_by_label(CANCEL).click();
        h.run_steps(3);
        assert!(h.query_by_label(CANCEL).is_none());
        assert!(h.query_by_label(RUN).is_some(), "nothing ran before it");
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
        assert_eq!(page.snapshot().bar.status[0].1, "Checking 1 of 12");
        page.running = None;
        assert_eq!(page.snapshot().bar.status[0].1, STATE_ALL_GOOD);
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
        assert_eq!(
            view::fix_of(fail).map(|f| (f.label, f.page)),
            Some((FIX_SHOW_LOAD_ORDER, PageId::LoadOrder))
        );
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
    fn the_demo_results_read_three_warnings_and_the_running_one_seven_of_twelve() {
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
}
