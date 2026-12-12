// SPDX-License-Identifier: GPL-3.0-only
//! The helpers the Mods page's tabs and the Stability tests page share: the tab strip, the cards' headers and running panels,
//! and the log of the Stability tests. The benchmark is on its own page ([`super::benchmarks`]), the location pictures on
//! the Side by side page ([`super::side_by_side`]).

pub(super) mod log;
pub(super) mod search;

use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, section_header_icon};
use eframe::egui::{self, RichText};

crate::texts!(TEXTS {
    STABILITY = "Stability test";
    RUN_STABILITY = "Run stability test";
    CANCEL_RUN = "Cancel";
    STABLE_NOW = "This version passed a stability test.";
    NOT_STABLE = "This version has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_MOD_HOVER = "No mod is on, so there is nothing to test.";
    LIST_READING_HOVER = "The mod list is still being read.";
    LIST_UNREAD_HOVER = "The mod list could not be read. Open Installed to see why.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
    CANNOT_START = "The stability test cannot start";
    BUSY_PICTURES = "Pictures are being taken.";
    BUSY_BENCHMARK = "A benchmark is running.";
    BUSY_STABILITY = "A stability test is running.";
    BUSY_GAME = "The game is running.";
    BUSY_REASON = "A job is running. The test can start when it ends.";
    BANNER_TESTING = "This version is being tested.";
    TESTING_NOW = "Testing now";
    STABILITY_BUSY_HOVER = "Another test is running.";
    KNOWN_STABLE = "Known stable versions";
    KNOWN_NONE = "None yet. A passed test adds the setup here.";
    FORGET = "Forget";
    KNOWN_PASSED = "Passed {date}";
    MATCHES_NOW = "Matches now";
    STARTED = "Stability test started";
    FINISHED = "Stability test finished";
    FINISHED_PASSED = "Passed";
    STOPPING_TEST = "Stopping the test";
    STOPPED_IN = "The game stopped in {place}";
    COULD_NOT_RUN = "The stability test could not run";
    PASSED = "Passed";
    CRASHED = "Crashed";
    SHOW_IN_LOG = "Show in log";
    LOG = "Log";
    LOG_CLEAN = "Clean";
    LOG_SCROLL = "Full log";
    WARNING = "Warning";
    ERROR = "Error";
    LOG_NONE = "No warnings or errors from the last runs.";
    FULL_LOG = "Full log";
    SEARCH_LOG = "Search the log";
    NOTHING_MATCHES = "Nothing matches.";
    TAB_STRIP = "Mods page tabs";
    REASON_UNKNOWN = "The run ended before it said why.";
    JOB_UNKNOWN = "The Toolbox lost track of that job. Try again.";
    JOB_ENDED = "That job had already ended.";
    CANCELLED = "Cancelled";
    INTERRUPTED = "Stability test interrupted";
    INTERRUPTED_WHY = "The Toolbox closed before the test ended.";
});

/// Why the setup the Mods page shares cannot be tested or measured, if it cannot: a list not read yet, one that could not
/// be read, or one with no mod on. A list that is not read is never "no mod is on" (A59).
pub(super) fn setup_refusal(
    setup: Option<&raul_core::stability::Setup>,
    read: super::ModRead,
) -> Option<&'static str> {
    match setup {
        None if read == super::ModRead::Failed => Some(LIST_UNREAD_HOVER),
        None => Some(LIST_READING_HOVER),
        Some(s) if !s.mods.iter().any(|(_, on)| *on) => Some(NO_MOD_HOVER),
        Some(_) => None,
    }
}

/// The title of a fold row, painted rather than made a node of its own (the row carries the name for assistive
/// technology), and the demo's round fold button at its right end: the chevron points right, and down when `open`.
pub(super) fn fold_title(ui: &mut egui::Ui, t: &Tokens, text: &str, open: bool) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(crate::theme::base(ui.ctx())),
        t.muted.color(),
    );
    let row = ui.max_rect();
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    ui.painter().galley(rect.min, galley, t.muted.color());
    let centre = egui::pos2(row.right() - FOLD_BUTTON / 2.0, row.center().y);
    ui.painter()
        .circle_filled(centre, FOLD_BUTTON / 2.0, t.raise.color());
    let angle = if open {
        std::f32::consts::FRAC_PI_2
    } else {
        0.0
    };
    crate::icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.muted.color(),
        angle,
    );
}

/// The diameter of the round fold button (the demo's `.fold`).
pub(super) const FOLD_BUTTON: f32 = 32.0;

/// What the stability card was asked.
pub(super) enum Click {
    None,
    Run,
    Cancel,
}

/// Seconds since the Unix epoch.
pub(super) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// "3 warnings", "1 error".
pub(super) fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// Why a start was refused, in words: a job error's Rust `Debug` form says nothing to the person reading it.
pub(super) fn refused_reason(e: &raul_ui_model::job::JobError) -> &'static str {
    match e {
        raul_ui_model::job::JobError::Busy(_) => BUSY_REASON,
        raul_ui_model::job::JobError::Unknown(_) => JOB_UNKNOWN,
        raul_ui_model::job::JobError::NotCancellable(_) => JOB_ENDED,
    }
}

/// A card's header: the section bar with its icon and title, and `trailing` at its right end.
pub(super) fn card_header(
    ui: &mut egui::Ui,
    title: &str,
    icon: Option<Icon>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    let response = section_header_icon(ui, title, None, icon);
    let inner = response.rect.shrink2(egui::vec2(12.0, 0.0));
    let mut right = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    trailing(&mut right);
}

/// The running panel: the stage, the facts and the progress bar.
pub(super) fn run_panel(
    ui: &mut egui::Ui,
    t: &Tokens,
    stage: &str,
    facts: &str,
    fraction: impl Into<Option<f32>>,
) {
    egui::Frame::new()
        .fill(t.sunk.color())
        .corner_radius(widgets::sizes::ROW_RADIUS)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(stage).family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
            );
            ui.label(RichText::new(facts).color(t.muted.color()));
            ui.add_space(6.0);
            widgets::progress(ui, fraction.into());
        });
}

/// Why a run that starts the game cannot start now: another picture run, benchmark or stability test is going, or the
/// game itself is. Other jobs (key checks, reads, watchers) do not start the game, so they are no reason.
pub fn game_busy(jobs: &crate::jobs::Jobs, shell: &super::ShellState) -> Option<&'static str> {
    use raul_ui_service::registry::Action;
    match jobs.game_run() {
        Some(Action::Scene) => Some(BUSY_PICTURES),
        Some(Action::Bench) => Some(BUSY_BENCHMARK),
        Some(Action::Stability) => Some(BUSY_STABILITY),
        _ if shell.playing_since.is_some() || shell.starting_game => Some(BUSY_GAME),
        _ => None,
    }
}

/// The running stability test as one progress section in the shared style (the LOD build's): the step, the facts line
/// under it, and the bar with Cancel at its right end. Returns whether Cancel was pressed.
pub(super) fn running_section(
    ui: &mut egui::Ui,
    t: &Tokens,
    step: &str,
    facts: &str,
    fraction: f32,
) -> bool {
    let mut cancel = false;
    ui.label(RichText::new(step).family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())));
    ui.label(RichText::new(facts).color(t.muted.color()));
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            cancel = widgets::small_button(ui, widgets::ButtonKind::Ghost, CANCEL_RUN).clicked();
            widgets::progress(ui, Some(fraction));
        });
    });
    cancel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::ModRead;
    use raul_core::stability::Setup;

    fn setup(on: bool) -> Setup {
        Setup {
            mods: vec![("Alpha".to_owned(), on)],
            plugins: Vec::new(),
            ttw: false,
        }
    }

    /// A list not read yet, one that could not be read and one with no mod on each say their own reason (A59).
    #[test]
    fn a_setup_that_cannot_be_tested_says_why() {
        assert_eq!(
            setup_refusal(None, ModRead::Unread),
            Some(LIST_READING_HOVER)
        );
        assert_eq!(
            setup_refusal(None, ModRead::Failed),
            Some(LIST_UNREAD_HOVER)
        );
        assert_eq!(
            setup_refusal(Some(&setup(false)), ModRead::Read),
            Some(NO_MOD_HOVER)
        );
        assert_eq!(setup_refusal(Some(&setup(true)), ModRead::Read), None);
    }
}
