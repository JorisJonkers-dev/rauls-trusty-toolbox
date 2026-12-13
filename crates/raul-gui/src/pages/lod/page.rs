// SPDX-License-Identifier: GPL-3.0-only
//! The LOD page in the frame's slots: it builds the view data once a frame, draws its bar and its body from it, and
//! acts on the [`Event`]s that come back.

use super::ui::{self, Events};
use super::view::{Do, Event, Tab};
use super::{
    BUILD_NOT_NOW, GENERATE_DIALOG, Job, Lod, PRESET_DIALOG, STATUS_STOPPING, STOP_ACTION,
    STOP_COST, STOP_DIALOG, STOP_TITLE, manage, say,
};
use crate::dialog::{Answer, Dialog};
use crate::pages::PageCx;
use crate::pages::lod_settings::Act;
use crate::pages::lod_settings::ui::Acts;
use crate::pages::settings::READ_TIMEOUT;
use eframe::egui;
use raul_ui_model::pages::lod::Phase;
use raul_ui_model::pages::lod_quality::preset_of;
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::{PageId, View as Where};

impl Lod {
    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, events: Vec<Event>) {
        for event in events {
            self.apply_one(cx, event);
        }
    }

    fn apply_one(&mut self, cx: &mut PageCx<'_>, event: Event) {
        match event {
            Event::Tab(tab) => self.tab = tab,
            Event::Do(Do::Build) => {
                if let Some(instance) = self.state.instance.clone() {
                    self.ask_generate(cx, &instance);
                }
            }
            Event::Do(Do::Cancel) => cx.dialogs.open(Dialog::confirm(
                STOP_DIALOG,
                STOP_TITLE,
                STOP_COST,
                STOP_ACTION,
            )),
            Event::Do(Do::StopAgain) => {
                self.stop(cx);
                // A run already asked to stop takes no second ask: the click is answered in words.
                say(cx, STATUS_STOPPING);
            }
            Event::Do(Do::Manage) => {
                if let Some(name) = self.built_mod() {
                    manage(cx, &name);
                }
            }
            Event::Preset(preset) => {
                let chosen = self
                    .settings
                    .as_ref()
                    .map(preset_of)
                    .or(Some(self.built_preset));
                if chosen != Some(Some(preset)) {
                    self.choose_preset(cx, preset);
                }
            }
            Event::RetrySettings => {
                self.settings_problem = None;
                self.run(cx, Job::Settings);
                // One Try again for the one read of the settings, whichever of the two reads failed.
                if matches!(self.tune.state.doc, Fetch::Failed(_)) {
                    self.tune.apply(cx, vec![Act::Retry]);
                }
            }
            Event::RetryPlan => self.run(cx, Job::Plan),
            Event::OpenSettings => cx.shell.go_to = Some(Where::Page(PageId::Settings)),
            Event::OpenLoadOrder => cx.shell.go_to = Some(Where::Page(PageId::LoadOrder)),
            Event::OpenCollections => cx.shell.go_to = Some(Where::Page(PageId::Collections)),
            Event::Advanced => self.tune.apply(cx, vec![Act::Advanced]),
        }
    }

    /// Takes in what the settings answered, and tells what they changed to what the page reads of them: the quality,
    /// the estimate and how up to date the LOD is.
    pub(super) fn take_tune_answers(&mut self, cx: &mut PageCx<'_>) {
        self.tune.take_answers(cx);
        if self.tune.take_changed() {
            self.run(cx, Job::Settings);
            self.run(cx, Job::Existing);
            self.run(cx, Job::Estimate);
        }
    }

    /// Takes in what happened since the last frame, then builds the view the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let back = self.visits.returned(ctx);
        self.follow_instance(cx);
        self.read_after_switch(cx);
        // A plan read in the background before the page was ever opened may have failed (the Profile did not allow
        // the LOD yet). The first look at the page reads it again, as a return does.
        self.visits.loaded = true;
        let failed_unseen = std::mem::take(&mut self.unseen_read) && self.state.plan.is_none();
        if (back || failed_unseen) && self.state.phase == Phase::Planned {
            self.refresh(cx);
        }
        self.take_answers(cx);
        if self.settings_timeout(std::time::Instant::now()) {
            ctx.request_repaint();
        } else if let Some(started) = self.settings_since {
            ctx.request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
        }
        // Every plan read is timed, the first one and a re-read over an earlier plan alike.
        match self.state.instance.clone() {
            Some(instance) if self.state.phase == Phase::Planning => {
                let started = *self
                    .waiting_since
                    .get_or_insert_with(std::time::Instant::now);
                if self.plan_timeout(&instance, std::time::Instant::now()) {
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
                }
            }
            _ => self.waiting_since = None,
        }
        self.answer_dialogs(cx);
        self.track_progress(cx);
        if matches!(self.state.phase, Phase::Generating | Phase::Stopping) {
            // The time on screen moves once a second.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.tab == Tab::Settings && self.state.instance.is_some() {
            self.tune.update(cx, ctx);
            self.take_tune_answers(cx);
        }
        self.frame = Some(self.current_view());
    }

    /// What the dialogs of the page were answered.
    fn answer_dialogs(&mut self, cx: &mut PageCx<'_>) {
        // The answer counts only for the Instance the dialog named, and only while nothing runs.
        if let Some(answer) = cx.dialogs.take_answer(GENERATE_DIALOG) {
            let asked = self.asked.take();
            if answer == Answer::Confirmed {
                if self.state.phase == Phase::Planned
                    && asked.is_some()
                    && asked == self.state.instance
                {
                    self.run(cx, Job::Generate);
                } else if asked.is_some() {
                    // The page re-plans or changed Instance while the dialog was open: said, not dropped.
                    say(cx, BUILD_NOT_NOW);
                }
            }
        }
        if cx.dialogs.take_answer(STOP_DIALOG) == Some(Answer::Confirmed)
            && self.state.phase == Phase::Generating
        {
            self.stop(cx);
        }
        if cx.dialogs.take_answer(PRESET_DIALOG) == Some(Answer::Confirmed)
            && let Some(preset) = self.asked_preset.take()
        {
            self.apply_preset(cx, preset);
        }
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the view is built once,
    /// and the slots draw it and act on what the person pressed.
    pub(in crate::pages) fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(ui.ctx(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }

    fn bar(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = Events::default();
        // A scope of its own: what the bar draws (a status that comes and goes) must not shift the ids of the body
        // after it.
        ui.push_id("lod-bar", |ui| ui::bar(ui, &view.bar, &events));
        self.frame = Some(view);
        self.apply(cx, events.take());
    }

    fn body(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = Events::default();
        let acts = Acts::default();
        ui::body(ui, &view, &mut self.tune.state.fields, &events, &acts);
        if cx
            .shell
            .unsaved
            .as_ref()
            .is_some_and(|u| !u.changes().is_empty() && !u.is_dismissed())
        {
            ui.add_space(ui::BAR_ROOM);
        }
        self.frame = Some(view);
        let acts = acts.take();
        if acts.contains(&Act::Retry) && self.settings_problem.is_some() {
            self.apply(cx, vec![Event::RetrySettings]);
        }
        self.tune.apply(cx, acts);
        self.apply(cx, events.take());
    }

    fn over(ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let full = ui.max_rect();
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            cx.shell.unsaved.as_mut(),
            Where::Page(PageId::Lod),
        );
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Lod,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        self.page.bar(ui, self.cx);
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        self.page.body(ui, self.cx);
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        Lod::over(ui, self.cx);
    }
}
