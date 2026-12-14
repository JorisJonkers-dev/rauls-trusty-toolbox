// SPDX-License-Identifier: GPL-3.0-only
//! How Home's state becomes what it shows: pure functions of the page's state, tested without drawing.

use super::view::{self, Check, Failed, Fix, Hero, Job, Kind, Next, Snapshot, Stop, StopRow};
use super::{
    ADD, BUILD_LOD, CHECK_STOPPED, CHECK_STOPPED_MANY, CHECK_STOPPED_ONE, CHECK_WARNED,
    CHECK_WARNED_MANY, CHECK_WARNED_ONE, DETAIL_COPY_ROW, FIX, Home, LINE_ATTENTION,
    LINE_PLAY_STOPPED, LINE_PLAY_WARNED, LINE_STARTING, LINE_WARNINGS, LOD_NOT_BUILT,
    MARK_NOT_CHECKED, Mark, PlayCheck, RAUL_ENDED, RAUL_ENDED_STOPPED, RAUL_READY, REBUILD_LOD,
    REVIEW, ROW_ENGINE, ROW_LOD, ROW_MOD_SETUP, ROW_MODS, RUN_FAILED, STATE_ATTENTION,
    STATE_CHECKING, STATE_NOT_READY, STATE_READY, STATE_RUNNING, STATE_STARTING, STATE_STOPPED,
    STATE_WARNINGS, TAG_STABLE, TAG_UNTESTED, mark_word, revert_offered, row_title,
};
use crate::pages::PageCx;
use crate::pages::mods_test::TESTING_NOW;
use crate::pages::shared::without_command_hints;
use crate::ui::status::Kind as StatusKind;
use raul_core::playtime::duration_text;
use raul_ui_model::pages::home::{Launch, Level, Readiness, Row, RowId, Why};
use raul_ui_model::pages::{PageId, View};

/// How many reads the checks before play wait for.
const READS: usize = 5;

impl Home {
    /// Everything the page shows this frame.
    pub(super) fn snapshot(&self, cx: &PageCx<'_>, now: u64, offset: i32) -> Snapshot {
        let revert = revert_offered(cx.shell.can_revert_stable, self.pending_revert());
        let testing = cx.shell.stability_running.is_some();
        let checks = self.checks(cx.shell.engine_version.is_some());
        Snapshot {
            job: self.job(),
            stop: self.stop(revert, testing),
            failed: self.failed(),
            // A running test is one snackbar, the job's own: the shell draws it on every page but the test's.
            snack: (self.banner_shows() && !testing).then_some(revert),
            hero: self.hero(testing),
            checks,
            sessions: view::sessions(&self.playtime, now, offset),
        }
    }

    /// The kind, title and muted line of the state.
    pub(super) fn headline(&self) -> (Kind, &'static str, Option<String>) {
        let warned = self.warnings() > 0;
        match (&self.check, &self.state.launch) {
            (_, Launch::Started) => {
                return (Kind::Ok, STATE_RUNNING, Some(self.playing_line()));
            }
            (_, Launch::Starting) => {
                return (Kind::Run, STATE_STARTING, Some(LINE_STARTING.to_owned()));
            }
            (Some(PlayCheck::Stopped { .. }), _) => {
                return (
                    Kind::Fail,
                    STATE_STOPPED,
                    Some(LINE_PLAY_STOPPED.to_owned()),
                );
            }
            (Some(PlayCheck::Warned), _) => {
                return (
                    Kind::Warn,
                    STATE_WARNINGS,
                    Some(LINE_PLAY_WARNED.to_owned()),
                );
            }
            _ => {}
        }
        let ended = match &self.state.launch {
            Launch::Ended { stopped: true } => Some(RAUL_ENDED_STOPPED),
            Launch::Ended { stopped: false } => Some(RAUL_ENDED),
            _ => None,
        };
        if let Some(line) = ended {
            return (Kind::Ok, STATE_READY, Some(line.to_owned()));
        }
        if matches!(self.state.launch, Launch::Failed(_)) {
            return (
                Kind::Fail,
                STATE_STOPPED,
                Some(LINE_PLAY_STOPPED.to_owned()),
            );
        }
        if self.state.block().is_some() {
            return (Kind::Fail, STATE_ATTENTION, Some(LINE_ATTENTION.to_owned()));
        }
        if self.state.reading() {
            return (Kind::Run, STATE_CHECKING, None);
        }
        match self.state.readiness() {
            Readiness::Next(_) => (Kind::Warn, STATE_NOT_READY, None),
            _ if warned => (Kind::Warn, STATE_WARNINGS, Some(LINE_WARNINGS.to_owned())),
            _ => (Kind::Ok, STATE_READY, Some(RAUL_READY.to_owned())),
        }
    }

    /// The header's one status phrase: the headline, worded for the header.
    pub(super) fn headline_for_header(&self) -> &'static str {
        match self.headline().1 {
            STATE_STOPPED => super::STATE_STOPPED_HEADER,
            STATE_STARTING => super::STATE_STARTING_HEADER,
            phrase => phrase,
        }
    }

    /// The line under "Playing": the profile and how long the game has run.
    pub(super) fn playing_line(&self) -> String {
        let secs = self.watching.map_or(0, |w| w.started.elapsed().as_secs());
        format!("{} · {}", self.profile_name(), duration_text(secs))
    }

    /// The profile with how its mod setup was tested: "Hardcore · Not tested yet".
    fn profile_line(&self, testing: bool) -> String {
        let tag = match (self.stable_tag(), testing) {
            (Some(true), _) => Some(TAG_STABLE),
            // A test runs: the page says so even while the mod list is read again, so no page says the setup is
            // untested under a run.
            (_, true) => Some(TESTING_NOW),
            (Some(false), false) => Some(TAG_UNTESTED),
            (None, false) => None,
        };
        let name = match &self.version_name {
            Some(version) => format!("{} · {version}", self.profile_name()),
            None => self.profile_name().to_owned(),
        };
        match tag {
            Some(tag) => format!("{name} · {tag}"),
            None => name,
        }
    }

    /// The state hero: the state, the profile, and the next thing to do.
    fn hero(&self, testing: bool) -> Hero {
        let (kind, title, line) = self.headline();
        let busy = matches!(self.state.launch, Launch::Started | Launch::Starting);
        let next = if busy { None } else { self.next() };
        let playing = self.state.launch == Launch::Started;
        // The game that ended says so under the title: that is news, whatever else is to do next.
        let ended = matches!(self.state.launch, Launch::Ended { .. });
        let (sub, aside) = if playing {
            (self.playing_line(), None)
        } else if ended {
            (line.unwrap_or_default(), None)
        } else {
            (
                self.profile_line(testing),
                if next.is_none() { line } else { None },
            )
        };
        Hero {
            kind,
            title: title.to_owned(),
            sub,
            aside,
            next,
        }
    }

    /// The next thing to do: the first check that stands in the way, else a LOD that is not built.
    fn next(&self) -> Option<Next> {
        let warned: Vec<&str> = self
            .state
            .attention()
            .iter()
            .filter(|r| r.level == Level::Warning)
            .map(|r| row_title(r.id))
            .collect();
        if let Some((name, why, go)) = self.failed_checks().into_iter().next() {
            let label = if warned.contains(&name) { REVIEW } else { FIX };
            return Some(Next {
                aside: format!("{name}: {why}"),
                label: label.to_owned(),
                go,
            });
        }
        if let Some(version) = &self.toolbox_update {
            return Some(Next {
                aside: super::NEXT_TOOLBOX.replace("{version}", version),
                label: super::UPDATE.to_owned(),
                go: View::Page(PageId::Versions),
            });
        }
        (self.state.lod_generated == Some(false)).then(|| Next {
            aside: format!("{ROW_LOD}: {LOD_NOT_BUILT}"),
            label: BUILD_LOD.to_owned(),
            go: View::Page(PageId::Lod),
        })
    }

    /// How many of the reads the checks wait for have come in.
    fn reads_done(&self) -> usize {
        let read = !self.state.config.is_pending();
        // The mod list and the LOD are asked for once the Instance is known.
        let asked = read && self.state.instance_exists.is_some();
        [
            read,
            read && !self.state.load_order.is_pending(),
            read && !self.state.order_errors.is_pending(),
            asked && !self.pending.has(super::Job::Mods),
            asked && !self.pending.has(super::Job::Generated),
        ]
        .into_iter()
        .filter(|done| *done)
        .count()
    }

    /// The checks before play, while a Play that waited for the reads is on its way.
    fn job(&self) -> Option<Job> {
        (self.play_waiting && self.state.reading()).then(|| Job {
            bar: view::job_bar(self.reads_done(), READS),
        })
    }

    /// The game that did not start, with what it said.
    fn failed(&self) -> Option<Failed> {
        let Launch::Failed(said) = &self.state.launch else {
            return None;
        };
        let said = without_command_hints(said);
        Some(Failed {
            what: RUN_FAILED.what.to_owned(),
            detail: format!("{}\n{said}", RUN_FAILED.detail),
        })
    }

    /// The checks that stopped play, or the warnings before it.
    fn stop(&self, revert: bool, testing: bool) -> Option<Stop> {
        let log = raul_ui_service::failure_log::path().is_some_and(|p| p.is_file());
        match self.check.as_ref()? {
            PlayCheck::Stopped { rows } => {
                let n = rows.len();
                let count = if n == 1 {
                    CHECK_STOPPED_ONE.to_owned()
                } else {
                    CHECK_STOPPED_MANY.replace("{n}", &n.to_string())
                };
                let head = CHECK_STOPPED.replace("{n}", &count);
                let rows: Vec<StopRow> = rows
                    .iter()
                    .map(|(name, why, go)| StopRow {
                        name: (*name).to_owned(),
                        why: (*why).to_owned(),
                        go: *go,
                        button: None,
                        test: false,
                        revert: false,
                    })
                    .collect();
                Some(Stop {
                    details: details_text(&head, &rows),
                    first: rows.first().map(|r| Fix {
                        label: FIX.to_owned(),
                        icon: None,
                        go: r.go,
                    }),
                    head,
                    warn: false,
                    rows,
                    log,
                })
            }
            PlayCheck::Warned => {
                let mut rows: Vec<StopRow> = self
                    .state
                    .attention()
                    .iter()
                    .map(|r| StopRow {
                        name: row_title(r.id).to_owned(),
                        why: mark_word(r).to_owned(),
                        go: r.id.home(),
                        button: Some(if r.id == RowId::Lod {
                            if r.why == Why::LodStale {
                                REBUILD_LOD
                            } else {
                                BUILD_LOD
                            }
                        } else {
                            REVIEW
                        }),
                        test: false,
                        revert: false,
                    })
                    .collect();
                if self.stable_tag() == Some(false) {
                    rows.push(StopRow {
                        name: ROW_MOD_SETUP.to_owned(),
                        why: (if testing { TESTING_NOW } else { TAG_UNTESTED }).to_owned(),
                        go: View::Page(PageId::Stability),
                        button: None,
                        test: true,
                        revert,
                    });
                }
                let n = rows.len();
                let count = if n == 1 {
                    CHECK_WARNED_ONE.to_owned()
                } else {
                    CHECK_WARNED_MANY.replace("{n}", &n.to_string())
                };
                let head = CHECK_WARNED.replace("{n}", &count);
                Some(Stop {
                    details: details_text(&head, &rows),
                    head,
                    warn: true,
                    rows,
                    first: None,
                    log,
                })
            }
        }
    }

    /// The checks, the failed and the warned first: one row for each readiness row, and the Engine and the Mods
    /// beside them.
    fn checks(&self, engine_known: bool) -> Vec<Check> {
        // Toolbox storage shows only when it needs a look, as in the demo.
        let rows: Vec<Row> = self
            .state
            .rows()
            .into_iter()
            .filter(|r| r.id != RowId::Storage || r.level != Level::Ok)
            .collect();
        let mut checks = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            // The Engine is second, where the demo puts it. It is linked into raul and its version is the top bar's:
            // without one it could not be read, and the row says so.
            if index == 1 && !engine_known {
                checks.push(Check {
                    name: ROW_ENGINE.to_owned(),
                    kind: view::status_of(Mark::Unset),
                    words: MARK_NOT_CHECKED.to_owned(),
                    hover: ROW_ENGINE.to_owned(),
                    fix: None,
                });
            }
            checks.push(self.check_of(row));
            if row.id == RowId::Ttw
                && let Some((hover, mark, words)) = self.mods_row()
            {
                checks.push(Check {
                    name: ROW_MODS.to_owned(),
                    kind: view::status_of(mark),
                    fix: fix_of(mark, ROW_MODS_VIEW),
                    words,
                    hover,
                });
            }
        }
        checks.sort_by_key(|c| view::order(c.kind));
        // The Toolbox's own update comes last, as in the demo: not a check of the setup, a thing to do.
        if let Some(version) = &self.toolbox_update {
            let words = super::TOOLBOX_AVAILABLE.replace("{version}", version);
            checks.push(Check {
                name: super::ROW_TOOLBOX.to_owned(),
                kind: StatusKind::Warn,
                hover: words.clone(),
                words,
                fix: Some(Fix {
                    label: super::UPDATE.to_owned(),
                    icon: None,
                    go: View::Page(PageId::Versions),
                }),
            });
        }
        checks
    }

    /// A readiness row as a check. A read that failed says so on its own row, instead of the mark of a read nobody
    /// asked for.
    fn check_of(&self, row: &Row) -> Check {
        let (mark, hover, words) = self.row_view(row);
        let add = row.id == RowId::Ttw && row.level == Level::NotSet && self.mods_error.is_none();
        let fix = if add {
            Some(Fix {
                label: ADD.to_owned(),
                icon: Some(crate::ui::types::IconName::Plus),
                go: row.id.home(),
            })
        } else {
            fix_of(mark, row.id.home())
        };
        Check {
            name: row_title(row.id).to_owned(),
            kind: view::status_of(mark),
            words,
            hover,
            fix,
        }
    }
}

/// The page the Mods check opens.
const ROW_MODS_VIEW: View = View::Page(PageId::Mods);

/// The button of a check: Fix for one that failed, Review for one that warns.
fn fix_of(mark: Mark, go: View) -> Option<Fix> {
    let label = match mark {
        Mark::Problem => FIX,
        Mark::Warning => REVIEW,
        _ => return None,
    };
    Some(Fix {
        label: label.to_owned(),
        icon: None,
        go,
    })
}

/// What "Copy details" puts on the clipboard: the head and a line for each check.
fn details_text(head: &str, rows: &[StopRow]) -> String {
    let mut text = head.to_owned();
    for row in rows {
        text.push('\n');
        text.push_str(
            &DETAIL_COPY_ROW
                .replace("{name}", &row.name)
                .replace("{why}", &row.why),
        );
    }
    text
}
