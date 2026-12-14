// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStepProgress.vue`: the progress of a Setup step's work (engine, TTW, LOD): the bar with its
//! percentage, and under it the stage the work is in ("Step 2 of 4 · Converting sound") while it runs. `err`
//! turns the bar red (a failed download keeps its place).

use super::time_bar::TimeBar;
use super::types::{BarSeg, SegKind};
use eframe::egui;

crate::texts!(TEXTS {
    STEP = "Step";
    OF = "of";
});

/// The progress of a step (`UiStepProgress`).
#[derive(Debug, Clone)]
#[must_use]
pub struct StepProgress {
    pct: f32,
    err: bool,
    stages: Option<Vec<String>>,
    stage: usize,
    done: bool,
    right: Option<String>,
    ind: bool,
}

impl StepProgress {
    /// The progress at `pct` percent.
    pub fn new(pct: f32) -> Self {
        Self {
            pct,
            err: false,
            stages: None,
            stage: 0,
            done: false,
            right: None,
            ind: false,
        }
    }

    /// `err`: the bar is red.
    pub fn err(mut self, err: bool) -> Self {
        self.err = err;
        self
    }

    /// `stages`: the names of the stages.
    pub fn stages<S: Into<String>>(mut self, stages: impl IntoIterator<Item = S>) -> Self {
        self.stages = Some(stages.into_iter().map(Into::into).collect());
        self
    }

    /// `stage`: the stage the work is in, from 0.
    pub fn stage(mut self, stage: usize) -> Self {
        self.stage = stage;
        self
    }

    /// `done`: the work is done: the line under the bar is gone.
    pub fn done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    /// `right`: the time left, at the right end under the bar.
    pub fn right(mut self, right: impl Into<String>) -> Self {
        self.right = Some(right.into());
        self
    }

    /// `ind`: not knowing how far the work is: the bar slides and says no percentage. The app's own addition: the
    /// demo's work always knows its share; a phase of a real run may not.
    pub fn ind(mut self, ind: bool) -> Self {
        self.ind = ind;
        self
    }

    /// The text under the left end: the stage the work is in, while it runs.
    fn left(&self) -> Option<String> {
        let stages = self.stages.as_ref().filter(|_| !self.done)?;
        let name = stages.get(self.stage).map_or("", String::as_str);
        Some(format!(
            "{STEP} {} {OF} {} \u{b7} {name}",
            self.stage + 1,
            stages.len()
        ))
    }

    /// The percent as the demo writes it: without a fraction when it has none.
    fn percent(&self) -> String {
        if self.pct.fract() == 0.0 {
            format!("{:.0} %", self.pct)
        } else {
            format!("{} %", self.pct)
        }
    }

    /// Draws the progress and returns the response of its bar.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let kind = if self.err { SegKind::Fail } else { SegKind::Ok };
        let mut bar = TimeBar::new()
            .segs([BarSeg::new(kind, self.pct)])
            .total(100.0)
            .centre(self.percent());
        if self.ind {
            bar = bar.ind(true).centre(String::new());
        }
        if let Some(left) = self.left() {
            bar = bar.left(left);
        }
        if let Some(right) = self.right.filter(|_| !self.done) {
            bar = bar.right(right);
        }
        bar.show(ui)
    }
}

crate::texts!(DEMO {
    DEMO_DOWNLOADING = "Downloading";
    DEMO_CHECKING = "Checking the download";
    DEMO_UNPACKING = "Unpacking";
    DEMO_LEFT = "12s left";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let stages = [DEMO_DOWNLOADING, DEMO_CHECKING, DEMO_UNPACKING];
    ui.spacing_mut().item_spacing.y = super::tokens::GAP_L;
    StepProgress::new(42.0)
        .stages(stages)
        .stage(1)
        .right(DEMO_LEFT)
        .show(ui);
    StepProgress::new(100.0)
        .stages(stages)
        .stage(2)
        .done(true)
        .show(ui);
    StepProgress::new(42.0).err(true).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_line_under_the_bar_names_the_stage_while_the_work_runs() {
        let stages = ["Downloading", "Checking the download", "Unpacking"];
        let running = StepProgress::new(42.0).stages(stages).stage(1);
        assert_eq!(
            running.left().as_deref(),
            Some("Step 2 of 3 \u{b7} Checking the download")
        );
        assert_eq!(
            StepProgress::new(0.0).stages(stages).left().as_deref(),
            Some("Step 1 of 3 \u{b7} Downloading")
        );
        assert_eq!(
            StepProgress::new(0.0)
                .stages(stages)
                .stage(7)
                .left()
                .as_deref(),
            Some("Step 8 of 3 \u{b7} ")
        );
        assert_eq!(running.clone().done(true).left(), None);
        assert_eq!(StepProgress::new(42.0).left(), None);
        assert_eq!(running.percent(), "42 %");
        assert_eq!(StepProgress::new(12.5).percent(), "12.5 %");
    }

    #[test]
    fn the_bar_shows_the_percent_the_stage_and_the_time_left() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            StepProgress::new(42.0)
                .stages(["Downloading", "Unpacking"])
                .right("12s left")
                .show(ui);
        });
        let bar = h.get_by_role(egui::Role::ProgressIndicator);
        assert_eq!(bar.accesskit_node().numeric_value(), Some(42.0));
        assert_eq!(bar.accesskit_node().max_numeric_value(), Some(100.0));
        assert!(h.query_by_label("42 %").is_some());
        assert!(h.query_by_label("Step 1 of 2 \u{b7} Downloading").is_some());
        assert!(h.query_by_label("12s left").is_some());
        assert!(!testing::painted(&h, c.err));
    }

    #[test]
    fn a_done_step_has_no_line_under_its_bar_and_a_failed_one_is_red() {
        let h = testing::harness(|ui| {
            StepProgress::new(100.0)
                .stages(["Downloading", "Unpacking"])
                .stage(1)
                .right("12s left")
                .done(true)
                .show(ui);
        });
        assert!(h.query_by_label("100 %").is_some());
        assert!(h.query_by_label("12s left").is_none());
        assert!(h.query_by_label_contains("Step").is_none());
        let failed = StepProgress::new(42.0).err(true);
        assert!(failed.err && failed.left().is_none());
        let mut h = testing::harness(|ui| {
            StepProgress::new(42.0).err(true).show(ui);
        });
        h.run_steps(2);
        assert!(h.query_by_label("42 %").is_some());
    }

    #[test]
    fn work_of_an_unknown_share_slides_and_says_no_percentage() {
        let mut h = testing::harness(|ui| {
            StepProgress::new(0.0)
                .ind(true)
                .stages(["Downloading", "Unpacking"])
                .show(ui);
        });
        h.run_steps(2);
        let bar = h.get_by_role(egui::Role::ProgressIndicator);
        assert_eq!(bar.accesskit_node().numeric_value(), Some(0.0));
        assert!(h.query_by_label("0 %").is_none());
        assert!(h.query_by_label("Step 1 of 2 \u{b7} Downloading").is_some());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
