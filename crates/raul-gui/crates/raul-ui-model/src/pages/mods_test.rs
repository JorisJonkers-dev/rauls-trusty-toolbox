// SPDX-License-Identifier: GPL-3.0-only
//! The toolkit-free state of the "Test your setup" tab of the Mods page (F-TEST-01, F-TEST-06): the stability test
//! card with its states, and the log under it.
//!
//! The tab is built from states, not from runs: no command of `raul` or the engine runs a stability test with live
//! progress yet, so nothing here starts one by itself. The model takes a run's progress and its end from whoever
//! drives it, and keeps the rules: which line shows, what "passed" and "crashed" say, and what the log shows.
//! The Known stable record lives in `raul_core::stability::Stability`; the window calls `record_pass` with the label
//! [`State::finish_passed`] returns.

pub mod chart;

/// Places the Mojave sweep loads.
pub const MOJAVE_PLACES: u32 = 80;
/// Places the Capital Wasteland sweep adds when Tale of Two Wastelands is in.
pub const CAPITAL_PLACES: u32 = 42;

/// How many places a stability run loads: the Mojave sweep, and the Capital Wasteland sweep with TTW.
pub fn place_count(ttw: bool) -> u32 {
    if ttw {
        MOJAVE_PLACES + CAPITAL_PLACES
    } else {
        MOJAVE_PLACES
    }
}

/// Places a stability run gets through in a minute: the engine loads a place, turns the camera once around, takes a few
/// steps and goes on, about ten seconds a place (the walk is 60 frames; the load is what takes the time). The old run held
/// each place for 420 frames and quoted two a minute.
pub const PLACES_PER_MINUTE: u32 = 6;

/// The estimate of a run over `places` places, in minutes.
pub fn estimate_minutes(places: u32) -> u32 {
    places.div_ceil(PLACES_PER_MINUTE)
}

/// How far a running stability test is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// The place being loaded, 1 based.
    pub place: u32,
    /// How many places the run loads.
    pub total: u32,
    /// Minutes since the run started.
    pub minutes: u32,
    /// Hitches so far, `None` until the run counted one: the facts line says nothing about them then, rather than
    /// claiming there were none.
    pub hitches: Option<u32>,
}

impl Progress {
    /// The part done, 0 to 1.
    #[allow(clippy::cast_precision_loss)]
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        (self.place.saturating_sub(1).min(self.total) as f32 / self.total as f32).clamp(0.0, 1.0)
    }

    /// The stage line: "Loading cells · 23 of 122".
    pub fn stage_line(&self) -> String {
        format!("Loading cells · {} of {}", self.place, self.total)
    }

    /// The part done as a whole percentage, 0 to 100.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn percent(&self) -> u8 {
        (self.fraction() * 100.0).round().clamp(0.0, 100.0) as u8
    }

    /// The facts line: "12 % · about 18 min left · crashes 0 · hitches 2". The time left is the shared estimate
    /// ([`crate::eta::Eta`]) and is left out until there is one; the hitches are left out while the run has not counted
    /// any, rather than claiming there were none.
    pub fn facts_line(&self, minutes_left: Option<u32>) -> String {
        let mut line = format!("{} %", self.percent());
        if let Some(left) = crate::eta::minutes_left_text(minutes_left) {
            line.push_str(" · ");
            line.push_str(&left);
        }
        line.push_str(" · crashes 0");
        if let Some(h) = self.hitches {
            line.push_str(" · hitches ");
            line.push_str(&h.to_string());
        }
        line
    }
}

/// How a finished stability test ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Every place loaded.
    Passed {
        /// Places loaded.
        places: u32,
        /// Minutes it took.
        minutes: u32,
        /// Hitches seen.
        hitches: u32,
    },
    /// The game stopped.
    Crashed {
        /// The place it stopped in.
        place: String,
        /// Minutes into the run.
        minutes: u32,
    },
}

/// A finished stability test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// Unix seconds when it ended.
    pub at_secs: u64,
    /// How it ended.
    pub outcome: Outcome,
}

impl Finished {
    /// The result line: "27 Nov · in Freeside after 11 min", or "26 Nov · 80 cells, 40 min, 2 hitches".
    pub fn line(&self) -> String {
        let date = short_date(self.at_secs);
        match &self.outcome {
            Outcome::Passed {
                places,
                minutes,
                hitches,
            } => format!("{date} · {}", passed_label(*places, *minutes, *hitches)),
            Outcome::Crashed { place, minutes } => {
                format!("{date} · in {place} after {minutes} min")
            }
        }
    }

    /// Whether it passed.
    pub fn passed(&self) -> bool {
        matches!(self.outcome, Outcome::Passed { .. })
    }
}

/// "80 cells, 40 min, 2 hitches": the label a passed test is recorded with.
pub fn passed_label(places: u32, minutes: u32, hitches: u32) -> String {
    let hitch = if hitches == 1 { "hitch" } else { "hitches" };
    format!("{places} cells, {minutes} min, {hitches} {hitch}")
}

/// Unix seconds as "27 Nov" (UTC).
pub fn short_date(secs: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // Days since 1970-01-01 to a civil date (Hinnant's algorithm).
    let z = i64::try_from(secs / 86_400).unwrap_or(0) + 719_468;
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    format!(
        "{day} {}",
        MONTHS[usize::try_from(month - 1).unwrap_or(0) % 12]
    )
}

/// The tag in the card's header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// This exact setup passed a test.
    TestedStable,
    /// It did not.
    NotTested,
}

impl Chip {
    /// The chip for a setup: `None` when no mod is on, so there is nothing to test.
    pub fn of(any_mod_on: bool, known_stable: bool) -> Option<Chip> {
        any_mod_on.then_some(if known_stable {
            Chip::TestedStable
        } else {
            Chip::NotTested
        })
    }

    /// Its text.
    pub fn label(self) -> &'static str {
        match self {
            Chip::TestedStable => "Tested stable",
            Chip::NotTested => "Not tested yet",
        }
    }
}

/// How serious a log line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Level {
    /// Plain progress.
    Info,
    /// Something odd that did not stop the run.
    Warning,
    /// Something that stopped it.
    Error,
}

/// One line of the log of the last runs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LogLine {
    /// Its level.
    pub level: Level,
    /// Minutes and seconds into the run, "03:12".
    pub time: String,
    /// The line.
    pub text: String,
    /// More about it, shown when the line is opened.
    pub detail: String,
}

impl LogLine {
    /// A line.
    pub fn new(level: Level, time: &str, text: &str, detail: &str) -> LogLine {
        LogLine {
            level,
            time: time.to_owned(),
            text: text.to_owned(),
            detail: detail.to_owned(),
        }
    }
}

/// Which log lines show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFilter {
    /// Every line.
    #[default]
    All,
    /// Warnings only.
    Warnings,
    /// Errors only.
    Errors,
}

impl LogFilter {
    /// Every filter, in the order the control shows them.
    pub const ALL: [LogFilter; 3] = [LogFilter::All, LogFilter::Warnings, LogFilter::Errors];

    /// Its label.
    pub fn label(self) -> &'static str {
        match self {
            LogFilter::All => "All",
            LogFilter::Warnings => "Warnings",
            LogFilter::Errors => "Errors",
        }
    }

    fn lets(self, level: Level) -> bool {
        match self {
            LogFilter::All => true,
            LogFilter::Warnings => level == Level::Warning,
            LogFilter::Errors => level == Level::Error,
        }
    }
}

/// The most lines the log keeps; the oldest go first.
pub const LOG_MAX: usize = 5000;

/// "03:12" for 192 seconds; minutes go past 59 for a long run.
pub fn clock(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

/// The state of the tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// The running test, if one runs.
    pub running: Option<Progress>,
    /// The last test that ended.
    pub last: Option<Finished>,
    /// The log of the last runs.
    pub log: Vec<LogLine>,
    /// The log filter.
    pub filter: LogFilter,
    /// The log search text.
    pub query: String,
    /// Whether the full log is open.
    pub full_log_open: bool,
    /// The line opened in the full log, by index in `log`.
    pub opened: Option<usize>,
    /// Counts every change of the log through [`State::push_log`], so what is worked out from the log is worked out again
    /// only when it changed.
    pub revision: u64,
}

impl State {
    /// Adds a line to the log; the oldest line goes when the log is full, and the line opened stays the same line.
    pub fn push_log(&mut self, line: LogLine) {
        self.log.push(line);
        self.revision += 1;
        if self.log.len() > LOG_MAX {
            let over = self.log.len() - LOG_MAX;
            self.log.drain(..over);
            self.opened = self.opened.and_then(|i| i.checked_sub(over));
        }
    }

    /// Starts a run over `total` places. Refused (and `false`) while one runs.
    pub fn start(&mut self, total: u32) -> bool {
        if self.running.is_some() {
            return false;
        }
        self.running = Some(Progress {
            place: 1,
            total,
            minutes: 0,
            hitches: None,
        });
        true
    }

    /// Moves the running test on, with the hitches it has counted so far.
    pub fn advance(&mut self, place: u32, minutes: u32, hitches: u32) {
        if let Some(p) = &mut self.running {
            p.place = place.min(p.total);
            p.minutes = minutes;
            p.hitches = Some(hitches);
        }
    }

    /// Moves the running test on where the run reports its place and the time but no hitch count: what was counted
    /// before stays, and a run that counted none keeps saying nothing about them.
    pub fn advance_place(&mut self, place: u32, minutes: u32) {
        if let Some(p) = &mut self.running {
            p.place = place.min(p.total);
            p.minutes = minutes;
        }
    }

    /// Ends the run without a result: the last result stays.
    pub fn cancel(&mut self) {
        self.running = None;
    }

    /// Ends the run as passed at `now`; returns the label to record the pass with, `None` when nothing ran.
    pub fn finish_passed(&mut self, now: u64, minutes: u32, hitches: u32) -> Option<String> {
        let p = self.running.take()?;
        let label = passed_label(p.total, minutes, hitches);
        self.last = Some(Finished {
            at_secs: now,
            outcome: Outcome::Passed {
                places: p.total,
                minutes,
                hitches,
            },
        });
        Some(label)
    }

    /// Ends the run as crashed in `place` at `now`.
    pub fn finish_crashed(&mut self, now: u64, place: &str, minutes: u32) {
        if self.running.take().is_some() {
            self.last = Some(Finished {
                at_secs: now,
                outcome: Outcome::Crashed {
                    place: place.to_owned(),
                    minutes,
                },
            });
        }
    }

    /// "Show in log" on a crashed result: the full log opens on the errors.
    pub fn show_crash_in_log(&mut self) {
        self.filter = LogFilter::Errors;
        self.query.clear();
        self.full_log_open = true;
    }

    /// Warnings in the log.
    pub fn warnings(&self) -> usize {
        self.count(Level::Warning)
    }

    /// Errors in the log.
    pub fn errors(&self) -> usize {
        self.count(Level::Error)
    }

    fn count(&self, level: Level) -> usize {
        self.log.iter().filter(|l| l.level == level).count()
    }

    /// The last three lines that are not plain progress, oldest first.
    pub fn preview(&self) -> Vec<&LogLine> {
        let mut last: Vec<&LogLine> = self
            .log
            .iter()
            .rev()
            .filter(|l| l.level != Level::Info)
            .take(3)
            .collect();
        last.reverse();
        last
    }

    /// The indexes of the lines the filter and the search let through.
    pub fn shown(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        self.log
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                self.filter.lets(l.level)
                    && (q.is_empty()
                        || l.text.to_lowercase().contains(&q)
                        || l.detail.to_lowercase().contains(&q))
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Opens a line of the full log, or closes it when it is open.
    pub fn toggle_line(&mut self, index: usize) {
        self.opened = if self.opened == Some(index) {
            None
        } else {
            Some(index)
        };
    }

    /// The header line of the tab's state: what the card says about the run.
    pub fn note(&self, ttw: bool) -> String {
        let n = self.running.map_or_else(|| place_count(ttw), |p| p.total);
        format!(
            "Loads {n} places, a short look at each, about {} min",
            estimate_minutes(n)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log() -> Vec<LogLine> {
        vec![
            LogLine::new(Level::Info, "00:00", "Stability test started", "5 mods"),
            LogLine::new(
                Level::Warning,
                "03:12",
                "Missing texture in WFO.esp",
                "grey shrub",
            ),
            LogLine::new(
                Level::Warning,
                "06:40",
                "Slow place load: Freeside (2.1 s)",
                "",
            ),
            LogLine::new(Level::Warning, "09:05", "Face tint mismatch", ""),
            LogLine::new(
                Level::Error,
                "11:00",
                "Crashed in Freeside",
                "access violation",
            ),
        ]
    }

    #[test]
    fn the_run_covers_the_full_sweeps() {
        assert_eq!(place_count(false), 80);
        assert_eq!(place_count(true), 122);
        assert_eq!(estimate_minutes(80), 14);
        assert_eq!(estimate_minutes(122), 21);
        assert_eq!(estimate_minutes(1), 1);
        assert_eq!(estimate_minutes(0), 0);
    }

    #[test]
    fn a_running_test_says_the_place_and_the_progress() {
        let mut s = State::default();
        assert!(s.start(122));
        assert!(!s.start(80), "one run at a time");
        s.advance(23, 6, 0);
        let p = s.running.unwrap();
        assert_eq!(p.stage_line(), "Loading cells · 23 of 122");
        assert_eq!(p.facts_line(None), "18 % · crashes 0 · hitches 0");
        assert_eq!(
            p.facts_line(Some(14)),
            "18 % · about 14 min left · crashes 0 · hitches 0"
        );
        assert!((p.fraction() - 22.0 / 122.0).abs() < 1e-6);
        s.advance(500, 7, 1);
        assert_eq!(s.running.unwrap().place, 122);
    }

    #[test]
    fn a_run_that_counted_no_hitches_says_nothing_about_them() {
        // The engine reports the place and the time of a run, not its hitches: the facts line must not claim there
        // were none.
        let mut s = State::default();
        s.start(80);
        s.advance_place(21, 12);
        assert_eq!(
            s.running.unwrap().facts_line(None),
            "25 % · crashes 0",
            "no hitch count, so no claim"
        );
        // What a run counted stays when a later report carries no count.
        s.advance(24, 13, 2);
        s.advance_place(25, 13);
        let p = s.running.unwrap();
        assert_eq!(p.facts_line(None), "30 % · crashes 0 · hitches 2");
        assert_eq!(p.place, 25);
    }

    #[test]
    fn a_pass_gives_the_label_to_record_and_ends_the_run() {
        let mut s = State::default();
        assert_eq!(s.finish_passed(1, 1, 1), None);
        s.start(80);
        let label = s.finish_passed(1_700_000_000, 40, 1).unwrap();
        assert_eq!(label, "80 cells, 40 min, 1 hitch");
        assert!(s.running.is_none());
        let last = s.last.as_ref().unwrap();
        assert!(last.passed());
        assert_eq!(last.line(), "14 Nov · 80 cells, 40 min, 1 hitch");
    }

    #[test]
    fn a_crash_names_the_place_and_keeps_no_pass() {
        let mut s = State::default();
        s.start(80);
        s.finish_crashed(1_700_000_000, "Freeside", 11);
        let last = s.last.as_ref().unwrap();
        assert!(!last.passed());
        assert_eq!(last.line(), "14 Nov · in Freeside after 11 min");
    }

    #[test]
    fn cancelling_keeps_the_last_result() {
        let mut s = State::default();
        s.start(80);
        s.finish_crashed(0, "Primm", 3);
        s.start(80);
        s.cancel();
        assert!(s.running.is_none() && s.last.is_some());
    }

    #[test]
    fn the_chip_needs_a_mod_that_is_on() {
        assert_eq!(Chip::of(false, false), None);
        assert_eq!(Chip::of(true, false), Some(Chip::NotTested));
        assert_eq!(Chip::of(true, true), Some(Chip::TestedStable));
    }

    #[test]
    fn dates_are_utc_days_and_short_months() {
        assert_eq!(short_date(0), "1 Jan");
        assert_eq!(short_date(1_709_164_800), "29 Feb");
        assert_eq!(short_date(1_732_752_000), "28 Nov");
    }

    #[test]
    fn the_preview_is_the_last_three_lines_that_are_not_progress() {
        let s = State {
            log: log(),
            ..State::default()
        };
        let texts: Vec<&str> = s.preview().iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Slow place load: Freeside (2.1 s)",
                "Face tint mismatch",
                "Crashed in Freeside"
            ]
        );
        assert_eq!((s.warnings(), s.errors()), (3, 1));
    }

    #[test]
    fn show_in_log_opens_the_full_log_on_the_errors() {
        let mut s = State {
            log: log(),
            query: "texture".to_owned(),
            ..State::default()
        };
        s.show_crash_in_log();
        assert!(s.full_log_open);
        assert_eq!(s.filter, LogFilter::Errors);
        assert_eq!(s.shown(), vec![4]);
    }

    #[test]
    fn the_filter_and_the_search_narrow_the_log() {
        let mut s = State {
            log: log(),
            ..State::default()
        };
        assert_eq!(s.shown().len(), 5);
        s.filter = LogFilter::Warnings;
        assert_eq!(s.shown(), vec![1, 2, 3]);
        s.query = "  GREY ".to_owned();
        assert_eq!(
            s.shown(),
            vec![1],
            "the search reads the detail, in any case"
        );
        s.query = "zzz".to_owned();
        assert!(s.shown().is_empty());
    }

    #[test]
    fn a_line_opens_and_closes() {
        let mut s = State::default();
        s.toggle_line(2);
        assert_eq!(s.opened, Some(2));
        s.toggle_line(2);
        assert_eq!(s.opened, None);
    }

    #[test]
    fn the_note_follows_the_sweep() {
        let s = State::default();
        assert_eq!(
            s.note(false),
            "Loads 80 places, a short look at each, about 14 min"
        );
        assert_eq!(
            s.note(true),
            "Loads 122 places, a short look at each, about 21 min"
        );
    }

    #[test]
    fn the_log_keeps_the_newest_lines_and_the_opened_line_stays_the_same_line() {
        let mut s = State::default();
        for i in 0..LOG_MAX {
            s.push_log(LogLine::new(Level::Info, "00:00", &format!("line {i}"), ""));
        }
        s.toggle_line(LOG_MAX - 1);
        s.push_log(LogLine::new(Level::Warning, "00:01", "newest", ""));
        assert_eq!(s.log.len(), LOG_MAX);
        assert_eq!(s.log[0].text, "line 1");
        assert_eq!(s.log[LOG_MAX - 1].text, "newest");
        assert_eq!(s.opened, Some(LOG_MAX - 2));
        assert_eq!(s.revision, u64::try_from(LOG_MAX).unwrap() + 1);
        assert_eq!(s.log[LOG_MAX - 2].text, "line 4999");
        s.toggle_line(0);
        s.push_log(LogLine::new(Level::Info, "00:02", "x", ""));
        assert_eq!(s.opened, None, "the opened line went with the oldest");
    }

    #[test]
    fn a_clock_reads_minutes_and_seconds() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(192), "03:12");
        assert_eq!(clock(7_325), "122:05");
    }

    #[test]
    fn a_log_line_is_saved_and_read_back() {
        let line = LogLine::new(Level::Error, "11:02", "Stopped", "why");
        let text = serde_json::to_string(&line).unwrap();
        assert_eq!(serde_json::from_str::<LogLine>(&text).unwrap(), line);
    }
}
