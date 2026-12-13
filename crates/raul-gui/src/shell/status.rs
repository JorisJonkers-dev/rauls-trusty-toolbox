// SPDX-License-Identifier: GPL-3.0-only
//! The status line in the footer, which the demo's footer does not have: what really runs (the game, the LOD build
//! with its share done, the newest job with what it is doing), what the last action said, or Ready. Plain data for the
//! frame; nothing here draws.

use super::App;
use crate::catalogue as msg;
use raul_ui_model::job::{JobId, JobState, JobView};
use raul_ui_model::pages::{Flow, View};

crate::texts!(TEXTS {
    JOB_MORE = "{n} more";
});

/// How the status line reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Nothing runs.
    Idle,
    /// Something runs.
    Busy,
    /// The last action failed: the line is an error with its details to copy.
    Failed(msg::ErrorText),
}

/// The footer's content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FooterView {
    /// The status line.
    pub line: String,
    /// How it reads.
    pub tone: Tone,
    /// Whether the Shortcuts button is there (not during setup).
    pub shortcuts: bool,
}

impl App {
    /// The status line's live text, from what really runs: the game Home started, the LOD build with its share
    /// done, or the newest job with what it is doing and how far it is (the demo's footer line). `None` when nothing
    /// runs.
    pub(super) fn live_status(&self) -> Option<String> {
        if let Some(since) = self.shell.playing_since {
            return Some(format!(
                "{} · {} · {}",
                msg::PLAYING,
                self.profiles.active().name,
                raul_core::playtime::duration_text(since.elapsed().as_secs())
            ));
        }
        // A quiet job is a follow-up its page shows itself (the check after a Nexus save, say): the footer keeps
        // naming what the action before it did rather than that job (see `Jobs::quieten`).
        if self.jobs.in_flight() == 0 {
            return None;
        }
        let jobs = self.jobs.table().jobs();
        // A job on its way out says where the Cancel went: that note is worth more than the line for the work.
        if jobs.iter().any(|j| matches!(j.state, JobState::Cancelling))
            && let Some(note) = &self.shell.status
        {
            return Some(note.clone());
        }
        // A LOD build that started but has not reported yet is not in the table; it is named all the same, rather than
        // left as unnamed work or hidden behind another job's line.
        if let Some(id) = self.shell.lod_job
            && self.jobs.table().get(id).is_none()
            && !self.jobs.is_over(id)
        {
            let line = format!("{}…", msg::BUILDING_LOD);
            return Some(with_more(line, running_jobs(jobs).len()));
        }
        if let Some(line) = footer_line(jobs, self.shell.lod_job) {
            return Some(line);
        }
        // A job that started but whose first event is not in the table yet.
        (self.jobs.in_flight() > 0).then(|| msg::WORKING.to_owned())
    }

    /// What the footer shows now.
    pub(super) fn footer_view(&self) -> FooterView {
        let failed = self.shell.status_error;
        let doing = if failed.is_none() {
            self.live_status()
        } else {
            None
        };
        let busy = doing.is_some();
        let line = doing.unwrap_or_else(|| {
            self.shell
                .status
                .clone()
                .unwrap_or_else(|| msg::READY.to_owned())
        });
        // During setup the line says "Setup", or "Working…" while a job runs, and there is no Shortcuts.
        let wizard = self.view == View::Flow(Flow::Setup);
        let line = if wizard && failed.is_none() {
            (if self.jobs.in_flight() > 0 {
                msg::WORKING
            } else {
                msg::FLOW_SETUP
            })
            .to_owned()
        } else {
            line
        };
        let tone = match failed {
            Some(why) => Tone::Failed(why),
            None if busy => Tone::Busy,
            None => Tone::Idle,
        };
        FooterView {
            line,
            tone,
            shortcuts: !wizard,
        }
    }
}

/// The footer's line for the work that runs (the demo's `footHTML`): [`jobs_line`], with the number of jobs beside
/// the LOD build when it is the one named. `None` when nothing runs.
pub(super) fn footer_line(jobs: &[JobView], lod: Option<JobId>) -> Option<String> {
    let line = jobs_line(jobs, lod)?;
    let running = running_jobs(jobs);
    if running.iter().any(|j| Some(j.id) == lod) {
        return Some(with_more(line, running.len() - 1));
    }
    Some(line)
}

/// The jobs that have not ended.
fn running_jobs(jobs: &[JobView]) -> Vec<&JobView> {
    jobs.iter()
        .filter(|j| matches!(j.state, JobState::Running | JobState::Cancelling))
        .collect()
}

/// `line`, saying how many `more` jobs run beside the one it names.
fn with_more(line: String, more: usize) -> String {
    if more == 0 {
        return line;
    }
    format!("{line} · {}", JOB_MORE.replace("{n}", &more.to_string()))
}

/// The words for the job the footer names: the LOD build with its share done, or the newest other job with what it is
/// doing, how far it is and how many jobs run beside it. `None` when nothing runs.
fn jobs_line(jobs: &[JobView], lod: Option<JobId>) -> Option<String> {
    let running = running_jobs(jobs);
    let percent = |job: &JobView| {
        job.total
            .filter(|total| *total > 0)
            .map(|total| job.done.min(total) * 100 / total)
    };
    // The LOD build keeps its own words: its page shows the same numbers.
    if let Some(job) = lod.and_then(|id| running.iter().copied().find(|j| j.id == id)) {
        return Some(percent(job).map_or_else(
            || format!("{}…", msg::BUILDING_LOD),
            |p| format!("{} · {p} %", msg::BUILDING_LOD),
        ));
    }
    let newest = *running.last()?;
    let phase = newest.phase.trim();
    let label = if phase.is_empty() {
        msg::WORKING.trim_end_matches('…')
    } else {
        phase
    };
    let newest_line =
        percent(newest).map_or_else(|| format!("{label}…"), |p| format!("{label} · {p} %"));
    Some(with_more(newest_line, running.len() - 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_footer_counts_the_jobs_beside_the_lod_build() {
        use raul_ui_model::job::{JobEvent, JobTable};
        let mut table = JobTable::default();
        for (id, op) in [(1, "lod"), (2, "sort"), (3, "versions")] {
            table.apply(JobEvent::Started {
                id: JobId(id),
                op: op.to_owned(),
                writes: false,
                cancellable: false,
            });
            let line = footer_line(table.jobs(), Some(JobId(1)));
            let want = match id {
                1 => "Building LOD…",
                2 => "Building LOD… · 1 more",
                _ => "Building LOD… · 2 more",
            };
            assert_eq!(line.as_deref(), Some(want));
        }
        assert_eq!(
            footer_line(table.jobs(), None).as_deref(),
            Some("Working… · 2 more"),
            "without a LOD build the others are counted once"
        );
    }

    #[test]
    fn the_footer_names_the_job_that_runs_and_counts_the_others() {
        use raul_ui_model::job::{JobEvent, JobTable, Outcome};
        let mut table = JobTable::default();
        let started = |id: u64, op: &str| JobEvent::Started {
            id: JobId(id),
            op: op.to_owned(),
            writes: false,
            cancellable: false,
        };
        let progress = |id: u64, phase: &str, done: u64, total: u64| JobEvent::Progress {
            id: JobId(id),
            seq: 1,
            phase: phase.to_owned(),
            done,
            total: Some(total),
            message: None,
            minutes_left: None,
        };
        assert_eq!(jobs_line(&[], None), None, "nothing runs, nothing to say");
        table.apply(started(1, "sort"));
        table.apply(progress(1, "Sorting", 21, 50));
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Sorting · 42 %")
        );
        // A job with no estimate of its own keeps its words, and the ones beside it are counted.
        table.apply(started(2, "versions"));
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Working… · 1 more")
        );
        // The LOD build keeps its own words and the share its page shows.
        table.apply(started(3, "lod"));
        table.apply(progress(3, "Terrain", 1, 4));
        assert_eq!(
            jobs_line(table.jobs(), Some(JobId(3))).as_deref(),
            Some("Building LOD · 25 %")
        );
        table.apply(JobEvent::Finished {
            id: JobId(3),
            seq: 2,
            outcome: Outcome::Completed,
            exit: raul_ui_model::ExitClass::Ok,
        });
        table.apply(JobEvent::Finished {
            id: JobId(2),
            seq: 2,
            outcome: Outcome::Completed,
            exit: raul_ui_model::ExitClass::Ok,
        });
        assert_eq!(
            jobs_line(table.jobs(), None).as_deref(),
            Some("Sorting · 42 %"),
            "only the sort still runs"
        );
    }
}
