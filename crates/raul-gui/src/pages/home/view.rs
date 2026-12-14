// SPDX-License-Identifier: GPL-3.0-only
//! What Home shows, as plain data: built from the page's state once a frame (`snapshot.rs`), drawn by `slots.rs`,
//! which answers with [`Act`]s. Nothing here draws, so what is listed, in which order and with which words is tested
//! without a window (`HomePage.vue`).

use super::{DAY_TODAY, DAY_YESTERDAY, DAYS_AGO, IN_ALL};
use crate::mark::Mark;
use crate::ui::state_hero::HeroTone;
use crate::ui::status::Kind as StatusKind;
use crate::ui::types::{BarSeg, IconName, SegKind, TimeBar};
use raul_core::playtime::{Playtime, duration_text};
use raul_ui_model::pages::View;

/// How many sessions "Last played" lists.
pub const SESSIONS_SHOWN: usize = 4;

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Open this view: a Fix, a Review, an Add, or a row of the stopped or warned checks.
    Go(View),
    /// Leave the wait for the checks, so the game never starts later without a click.
    CancelWait,
    /// Close the notice of the checks, and do nothing.
    CancelCheck,
    /// Read everything again and press Play once the reads are in.
    CheckAgain,
    /// Start the game although warnings stand.
    PlayAnyway,
    /// Open the Stability tests page and start the run.
    RunTest,
    /// Ask whether to go back to the last stable setup.
    Revert,
    /// Hide the untested notice until the setup changes.
    NotNow,
    /// Put the details of the stopped play on the clipboard.
    Copy(String),
    /// Open the failure log.
    OpenLog,
}

/// What the hero says of the state of the profile: the demo's `kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Ready, or playing.
    Ok,
    /// Ready, with warnings.
    Warn,
    /// Needs attention, or play stopped.
    Fail,
    /// Checking or starting.
    Run,
}

impl Kind {
    /// The icon of the hero (`HERO_ICON`).
    pub fn icon(self) -> IconName {
        match self {
            Kind::Ok => IconName::Ok,
            Kind::Warn => IconName::Warn,
            Kind::Fail => IconName::Err,
            Kind::Run => IconName::Refresh,
        }
    }

    /// The tone of the hero (`HERO_TONE`).
    pub fn tone(self) -> HeroTone {
        match self {
            Kind::Ok => HeroTone::Ok,
            Kind::Warn => HeroTone::Warn,
            Kind::Fail => HeroTone::Err,
            Kind::Run => HeroTone::Off,
        }
    }
}

/// The next thing to do: the primary button of the hero and the line beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Next {
    /// The muted line beside the button: what it is about.
    pub aside: String,
    /// The words of the button.
    pub label: String,
    /// Where it goes.
    pub go: View,
}

/// The state hero.
#[derive(Debug, Clone, PartialEq)]
pub struct Hero {
    /// What the state is.
    pub kind: Kind,
    /// The state, in words.
    pub title: String,
    /// The line under it.
    pub sub: String,
    /// A line at the right end when there is nothing to do next.
    pub aside: Option<String>,
    /// The next thing to do.
    pub next: Option<Next>,
}

/// The checks before play that are on their way.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// The bar: which check of how many.
    pub bar: TimeBar,
}

/// A button of a row.
#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    /// Its words.
    pub label: String,
    /// Its icon.
    pub icon: Option<IconName>,
    /// Where it goes.
    pub go: View,
}

/// One row of the checks that stopped play, or warn before it.
#[derive(Debug, Clone, PartialEq)]
pub struct StopRow {
    /// The check.
    pub name: String,
    /// Why it stands in the way.
    pub why: String,
    /// The page of the check: the row opens it.
    pub go: View,
    /// The words of the row's button to its page.
    pub button: Option<&'static str>,
    /// The mod setup is untested: the row offers the run.
    pub test: bool,
    /// The row offers the way back to the last stable setup.
    pub revert: bool,
}

/// The checks that stopped play, or the warnings before it.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    /// "Play stopped: 2 checks failed", or "Before you play: 1 warning".
    pub head: String,
    /// Warnings, not failures: the game can start.
    pub warn: bool,
    /// The checks.
    pub rows: Vec<StopRow>,
    /// The fix of the first failed check: the primary button of a stop.
    pub first: Option<Fix>,
    /// The text "Copy details" puts on the clipboard.
    pub details: String,
    /// There is a failure log to open.
    pub log: bool,
}

/// The game did not start: what it said.
#[derive(Debug, Clone, PartialEq)]
pub struct Failed {
    /// What went wrong, as a short line.
    pub what: String,
    /// What was not changed, and what the command said.
    pub detail: String,
}

/// One row of the checks.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// The check.
    pub name: String,
    /// How it stands.
    pub kind: StatusKind,
    /// The state, in words.
    pub words: String,
    /// What it says on hover: the path, or why.
    pub hover: String,
    /// The button of the row.
    pub fix: Option<Fix>,
}

/// One session of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// The profile.
    pub name: String,
    /// The day.
    pub day: String,
    /// The time played.
    pub time: String,
}

/// The last sessions of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessions {
    /// The newest first.
    pub rows: Vec<Session>,
    /// "3 h in all".
    pub total: String,
}

/// Everything the page shows this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The checks before play, while they run.
    pub job: Option<Job>,
    /// The checks that stopped play, or the warnings.
    pub stop: Option<Stop>,
    /// The game that did not start.
    pub failed: Option<Failed>,
    /// The untested notice; whether it offers the way back to the last stable setup.
    pub snack: Option<bool>,
    /// The state.
    pub hero: Hero,
    /// The checks.
    pub checks: Vec<Check>,
    /// The last sessions.
    pub sessions: Option<Sessions>,
}

/// The kind of status a mark stands for.
pub fn status_of(mark: Mark) -> StatusKind {
    match mark {
        Mark::Ok => StatusKind::Ok,
        Mark::Warning => StatusKind::Warn,
        Mark::Problem => StatusKind::Fail,
        Mark::Info => StatusKind::Info,
        Mark::Working => StatusKind::Run,
        Mark::Unset => StatusKind::Off,
    }
}

/// Where a kind of status sorts: the failed first, then the warnings, then the rest (`ORD`).
pub fn order(kind: StatusKind) -> u8 {
    match kind {
        StatusKind::Fail | StatusKind::Err => 0,
        StatusKind::Warn => 1,
        _ => 2,
    }
}

/// The bar of the checks before play: which of `total` the reads are at, `done` of them in.
pub fn job_bar(done: usize, total: usize) -> TimeBar {
    let at = done.min(total);
    TimeBar {
        label: Some(
            super::CHECK_OF
                .replace("{n}", &(at + 1).min(total).to_string())
                .replace("{total}", &total.to_string()),
        ),
        segs: Some(vec![BarSeg::new(
            SegKind::Ok,
            f32::from(u16::try_from(at).unwrap_or(u16::MAX)),
        )]),
        total: Some(f32::from(u16::try_from(total).unwrap_or(u16::MAX))),
        ..TimeBar::default()
    }
}

/// The day of a session in words: today, yesterday, or how many days ago (`dayLabel`).
pub fn day_label(at: u64, now: u64, offset: i32) -> String {
    let day =
        |t: u64| (i64::try_from(t).unwrap_or(i64::MAX) + i64::from(offset)).div_euclid(86_400);
    match day(now) - day(at) {
        ..=0 => DAY_TODAY.to_owned(),
        1 => DAY_YESTERDAY.to_owned(),
        n => DAYS_AGO.replace("{n}", &n.to_string()),
    }
}

/// The last sessions of the game, newest first, and the time of all of them; `None` before the first.
pub fn sessions(playtime: &Playtime, now: u64, offset: i32) -> Option<Sessions> {
    let all = playtime.sessions();
    if all.is_empty() {
        return None;
    }
    Some(Sessions {
        rows: all
            .iter()
            .rev()
            .take(SESSIONS_SHOWN)
            .map(|s| Session {
                name: s.profile.clone(),
                day: day_label(s.ended, now, offset),
                time: duration_text(s.seconds()),
            })
            .collect(),
        total: IN_ALL.replace(
            "{total}",
            &duration_text(all.iter().map(raul_core::playtime::Session::seconds).sum()),
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400;

    #[test]
    fn a_kind_of_state_has_its_icon_and_tone() {
        assert_eq!(Kind::Ok.icon(), IconName::Ok);
        assert_eq!(Kind::Warn.icon(), IconName::Warn);
        assert_eq!(Kind::Fail.icon(), IconName::Err);
        assert_eq!(Kind::Run.icon(), IconName::Refresh);
        assert_eq!(Kind::Ok.tone(), HeroTone::Ok);
        assert_eq!(Kind::Warn.tone(), HeroTone::Warn);
        assert_eq!(Kind::Fail.tone(), HeroTone::Err);
        assert_eq!(Kind::Run.tone(), HeroTone::Off);
    }

    #[test]
    fn a_mark_is_the_status_of_its_meaning() {
        assert_eq!(status_of(Mark::Ok), StatusKind::Ok);
        assert_eq!(status_of(Mark::Warning), StatusKind::Warn);
        assert_eq!(status_of(Mark::Problem), StatusKind::Fail);
        assert_eq!(status_of(Mark::Info), StatusKind::Info);
        assert_eq!(status_of(Mark::Working), StatusKind::Run);
        assert_eq!(status_of(Mark::Unset), StatusKind::Off);
    }

    #[test]
    fn the_failed_sort_first_then_the_warnings() {
        let mut kinds = vec![
            StatusKind::Ok,
            StatusKind::Warn,
            StatusKind::Off,
            StatusKind::Fail,
            StatusKind::Err,
        ];
        kinds.sort_by_key(|k| order(*k));
        assert_eq!(
            kinds,
            [
                StatusKind::Fail,
                StatusKind::Err,
                StatusKind::Warn,
                StatusKind::Ok,
                StatusKind::Off
            ]
        );
    }

    #[test]
    fn the_bar_counts_the_check_it_is_at_and_never_past_the_last() {
        let bar = job_bar(2, 5);
        assert_eq!(bar.label.as_deref(), Some("Check 3 of 5"));
        assert_eq!(bar.total, Some(5.0));
        assert_eq!(bar.segs.as_ref().map(|s| s[0].size), Some(2.0));
        assert_eq!(job_bar(5, 5).label.as_deref(), Some("Check 5 of 5"));
        assert_eq!(job_bar(9, 5).label.as_deref(), Some("Check 5 of 5"));
    }

    #[test]
    fn a_day_is_today_yesterday_or_a_number_of_days_back() {
        let now = 100 * DAY + 3_600;
        assert_eq!(day_label(now - 60, now, 0), "Today");
        assert_eq!(day_label(100 * DAY, now, 0), "Today");
        assert_eq!(day_label(99 * DAY + 80_000, now, 0), "Yesterday");
        assert_eq!(day_label(97 * DAY, now, 0), "3 days ago");
        // The zone moves the midnight: one hour before UTC midnight is already tomorrow at +2 h.
        assert_eq!(
            day_label(100 * DAY - 3_600, 100 * DAY + 60, 2 * 3_600),
            "Today"
        );
        assert_eq!(day_label(100 * DAY - 3_600, 100 * DAY + 60, 0), "Yesterday");
        assert_eq!(
            day_label(now + DAY, now, 0),
            "Today",
            "a clock set back is today"
        );
    }

    #[test]
    fn the_sessions_list_the_last_four_newest_first_with_the_time_of_all() {
        let mut playtime = Playtime::default();
        assert_eq!(sessions(&playtime, 0, 0), None);
        for (n, profile) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
            let start = (n as u64) * 1_000;
            playtime.stop(playtime.start(profile, start), start + 600);
        }
        let now = 4_600;
        let list = sessions(&playtime, now, 0).unwrap();
        let names: Vec<&str> = list.rows.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["e", "d", "c", "b"]);
        assert_eq!(list.rows[0].day, "Today");
        assert_eq!(list.rows[0].time, "10 min");
        assert_eq!(list.total, "50 min in all", "all five, not the four shown");
    }
}
