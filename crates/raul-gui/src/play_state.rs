// SPDX-License-Identifier: GPL-3.0-only
//! The one rule for what the top bar's Play shows (#963). Nothing here draws: the shell, the sidebar and any other
//! place that needs to know whether the game can start asks [`play_state`] with the facts it has, and
//! [`game_job`] says which running job holds the game.
//!
//! The order is the rule: a running game shows Stop; a job that holds the game shows that job with a way to it; a
//! launch on its way shows Starting; a game that cannot start shows a disabled Play with the reason; else Play.

use crate::catalogue::ErrorText;
use raul_ui_model::job::{JobState, JobTable};
use raul_ui_model::pages::PageId;

/// A job that holds the game while it runs: the game cannot be started for the person until it ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameJob {
    /// The benchmark route.
    Benchmark,
    /// The stability test.
    Stability,
    /// Taking pictures of the places.
    Pictures,
}

impl GameJob {
    /// What the top bar says while this job runs.
    pub const fn label(self) -> &'static str {
        match self {
            GameJob::Benchmark => "Benchmark running",
            GameJob::Stability => "Stability test running",
            GameJob::Pictures => "Taking pictures",
        }
    }

    /// The page that shows the job.
    pub const fn page(self) -> PageId {
        match self {
            GameJob::Benchmark => PageId::Benchmarks,
            GameJob::Stability => PageId::Stability,
            GameJob::Pictures => PageId::SideBySide,
        }
    }

    /// What the job is called in the job table (the registry's command name).
    fn of_op(op: &str) -> Option<GameJob> {
        match op {
            "bench" => Some(GameJob::Benchmark),
            "stability" => Some(GameJob::Stability),
            "scene" => Some(GameJob::Pictures),
            _ => None,
        }
    }
}

/// The first running job of `table` that holds the game, if any.
pub fn game_job(table: &JobTable) -> Option<GameJob> {
    table
        .jobs()
        .iter()
        .filter(|j| matches!(j.state, JobState::Running | JobState::Cancelling))
        .find_map(|j| GameJob::of_op(&j.op))
}

/// What the rule is told.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayFacts {
    /// The game runs, started from Home.
    pub playing: bool,
    /// `raul run` is on its way.
    pub starting: bool,
    /// The job that holds the game.
    pub job: Option<GameJob>,
    /// Why the game cannot start otherwise.
    pub blocked: Option<ErrorText>,
}

/// What Play shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayState {
    /// The game runs: Stop.
    Playing,
    /// A job holds the game: the job, with a way to its page.
    Held(GameJob),
    /// The game is starting: a disabled, busy Play.
    Starting,
    /// The game cannot start: a disabled Play whose tooltip says why.
    Blocked(ErrorText),
    /// Play starts the game.
    Ready,
}

/// The one rule for Play's state.
pub fn play_state(facts: &PlayFacts) -> PlayState {
    if facts.playing {
        PlayState::Playing
    } else if let Some(job) = facts.job {
        PlayState::Held(job)
    } else if facts.starting {
        PlayState::Starting
    } else if let Some(why) = facts.blocked {
        PlayState::Blocked(why)
    } else {
        PlayState::Ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::PLAY_NO_GAME;
    use raul_ui_model::job::{JobEvent, JobId};

    fn started(id: u64, op: &str) -> JobEvent {
        JobEvent::Started {
            id: JobId(id),
            op: op.to_owned(),
            writes: false,
            cancellable: true,
        }
    }

    fn facts() -> PlayFacts {
        PlayFacts::default()
    }

    #[test]
    fn nothing_in_the_way_means_play_starts_the_game() {
        assert_eq!(play_state(&facts()), PlayState::Ready);
    }

    #[test]
    fn a_running_game_shows_stop_before_anything_else() {
        let f = PlayFacts {
            playing: true,
            starting: true,
            job: Some(GameJob::Benchmark),
            blocked: Some(PLAY_NO_GAME),
        };
        assert_eq!(play_state(&f), PlayState::Playing);
    }

    #[test]
    fn a_job_that_holds_the_game_is_shown_with_its_page() {
        for (job, label, page) in [
            (GameJob::Benchmark, "Benchmark running", PageId::Benchmarks),
            (
                GameJob::Stability,
                "Stability test running",
                PageId::Stability,
            ),
            (GameJob::Pictures, "Taking pictures", PageId::SideBySide),
        ] {
            let f = PlayFacts {
                job: Some(job),
                blocked: Some(PLAY_NO_GAME),
                ..facts()
            };
            assert_eq!(play_state(&f), PlayState::Held(job));
            assert_eq!((job.label(), job.page()), (label, page));
        }
    }

    #[test]
    fn a_launch_on_its_way_shows_starting() {
        let f = PlayFacts {
            starting: true,
            blocked: Some(PLAY_NO_GAME),
            ..facts()
        };
        assert_eq!(play_state(&f), PlayState::Starting);
    }

    #[test]
    fn a_game_that_cannot_start_shows_the_reason() {
        let f = PlayFacts {
            blocked: Some(PLAY_NO_GAME),
            ..facts()
        };
        assert_eq!(play_state(&f), PlayState::Blocked(PLAY_NO_GAME));
    }

    #[test]
    fn only_a_running_benchmark_stability_or_pictures_job_holds_the_game() {
        let mut table = JobTable::default();
        assert_eq!(game_job(&table), None);
        for (n, (op, held)) in [
            ("bench", Some(GameJob::Benchmark)),
            ("stability", Some(GameJob::Stability)),
            ("scene", Some(GameJob::Pictures)),
            ("sort", None),
        ]
        .into_iter()
        .enumerate()
        {
            let mut table = JobTable::default();
            table.apply(started(n as u64 + 1, op));
            assert_eq!(game_job(&table), held, "{op}");
        }
        table.apply(started(9, "bench"));
        assert_eq!(game_job(&table), Some(GameJob::Benchmark));
    }
}
