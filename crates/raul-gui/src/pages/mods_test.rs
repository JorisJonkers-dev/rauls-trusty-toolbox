// SPDX-License-Identifier: GPL-3.0-only
//! The "Test your setup" tab of the Mods page: the location pictures and the log of their runs. The benchmark has its own
//! page ([`super::benchmarks`]) and so does the stability test ([`super::stability`]).
//!
//! The pictures are taken by `raul scene run` and read from where the engine stored them ([`raul_ui_service::pictures`]).
//! The log keeps the warnings and errors of these runs. The tab follows its jobs on every page ([`TestTab::background`]),
//! so a run that ends elsewhere is recorded then.

pub(super) mod log;
mod pictures;
mod search;

use super::PageCx;
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, section_header_icon};
use eframe::egui::{self, RichText};
use raul_core::stability::Stability;
use raul_ui_model::pages::mods_test::State;

crate::texts!(TEXTS {
    STABILITY = "Stability test";
    RUN_STABILITY = "Run stability test";
    CANCEL_RUN = "Cancel";
    STABLE_NOW = "This version passed a stability test.";
    NOT_STABLE = "This version has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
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
    PICTURES = "Location pictures";
    TAKE_PICTURES = "Take pictures";
    NO_PICTURES = "No pictures yet.";
    PICTURES_NOTE = "Same spot, same time of day, side by side";
    TAKE_PICTURES_HOVER = "Another test is running.";
    TAKE_PICTURES_NO_INSTANCE = "There is no Instance to take pictures of.";
    NO_DATA_FOLDER = "Raul has no data folder here, so it has nowhere to keep pictures.";
    PICS_STARTED = "Taking pictures started";
    PICS_RUNNING = "Taking pictures";
    PICS_RUNNING_NOTE = "The game starts and visits each place · {s} s";
    PIC_NEW = "New pictures taken";
    COULD_NOT_PICS = "The pictures could not be taken";
    STOPPING_PICS = "Stopping the pictures";
    SEARCH_PLACES = "Search places";
    NO_PLACE_MATCH = "No place matches.";
    ALL_PLACES = "All {n}";
    FEWER_PLACES = "Fewer";
    PIC_SETS = "{n} sets";
    PIC_ZOOM_HINT = "Wheel zooms, drag pans, double-click resets";
    PIC_LOADING = "Loading the picture";
    PIC_MISSING = "This set has no picture of {place}.";
    PIC_BROKEN = "This picture cannot be shown: {why}";
    PIC_PICK_A = "Picture A";
    PIC_PICK_B = "Picture B";
    PIC_SINGLE_NAME = "Picture";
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
});

/// The tab's state, and the Known stable record it reads.
#[derive(Debug, Default)]
pub struct TestTab {
    /// Its toolkit-free state: the tab and the log of the pictures.
    pub state: State,
    /// The Known stable setups of the active profile, as the shell shares them.
    pub stability: Stability,
    /// The lines of the log that show.
    shown: log::Shown,
    /// The location pictures card.
    pub pictures: pictures::PicturesTab,
}

impl TestTab {
    /// A tab in `state`, as a fixture shows it.
    pub fn with(state: State) -> TestTab {
        TestTab {
            state,
            ..TestTab::default()
        }
    }

    /// Whether a run of pictures goes on: its result or its log line belongs to the profile it started in.
    pub fn running(&self) -> bool {
        self.pictures.busy()
    }

    /// Takes the Known stable record the shell shares.
    pub fn restore(&mut self, saved: &crate::store::AppState) {
        self.stability = saved.stability();
        self.state.revision += 1;
        self.state.opened = None;
    }

    /// Follows the pictures whichever page is open: new pictures are taken in when they end, not when the tab is next
    /// looked at.
    pub fn background(&mut self, cx: &mut PageCx<'_>) {
        let ctx = cx.repaint.clone();
        self.pictures.follow(ctx.as_ref(), cx, &mut self.state);
    }

    /// Draws the tab's content for the Instance `instance` and its Profile `profile`.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        instance: Option<&str>,
        profile: Option<&str>,
    ) {
        let t = *cx.tokens;
        // The record has one owner; this is its latest state, for the chip.
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        self.background(cx);
        let others = cx.jobs.in_flight() > 0;
        self.pictures
            .ui(ui, cx, &t, profile, instance, others, &mut self.state);
        log::card(ui, &t, &mut self.state, &mut self.shown);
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
