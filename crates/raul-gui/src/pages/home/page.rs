// SPDX-License-Identifier: GPL-3.0-only
//! Home in the frame's slots: it takes in what happened since the last frame, builds the snapshot once, draws its bar
//! and its body from it, and applies the [`Act`]s that come back.

use super::slots::{self, Acts};
use super::view::{Act, Snapshot};
use super::{Home, Launch, REVERT_DIALOG, now_secs};
use crate::dialog::Answer;
use crate::pages::PageCx;
use crate::pages::parts::rec_snack::{BANNER_HIDDEN_TOAST, run_stability_test};
use eframe::egui;
use raul_core::stability::signature;
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::{Flow, PageId, View};

impl Home {
    /// Takes in what happened since the last frame, then builds the snapshot the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let returned = self.visits.returned(ctx);
        if returned && self.play_waiting {
            // A Play that waited for the reads was left behind when the person opened another page: drop it, so
            // the game never starts later without a click.
            self.play_waiting = false;
            cx.shell.play_requested = false;
        }
        if returned && self.state.launch != Launch::Starting && !self.state.reading() {
            if self.state.launch == Launch::Started && self.watching.is_none() {
                // `raul run` returned once the game started and nothing follows it (an older or unknown run);
                // coming back, Home shows readiness again. A game that is followed stays running until it ends.
                self.state.launch = Launch::Idle;
            }
            self.state.config = Fetch::Idle;
            self.check = None;
        }
        if self.state.config == Fetch::Idle {
            let first = !self.visits.loaded;
            self.visits.loaded = true;
            self.load(cx, first);
        }
        self.take_answers(cx);
        self.share(cx);
        let resume = cx.shell.setup == crate::pages::SetupOffer::Resume
            && !self.state.offered_setup
            && self.state.config.ready().is_some();
        if (self.state.wants_setup() && cx.shell.setup == crate::pages::SetupOffer::Open) || resume
        {
            self.state.offered_setup = true;
            cx.shell.go_to = Some(View::Flow(Flow::Setup));
        }
        // Confirmed: go back to the last stable setup. Closed does nothing.
        if cx.dialogs.take_answer(REVERT_DIALOG) == Some(Answer::Confirmed) {
            self.revert(cx);
        }
        // The shell's Play: start once the reads are in; a block found by then is explained, not started.
        if cx.shell.play_requested {
            if self.state.reading() {
                self.play_waiting = true;
            } else {
                cx.shell.play_requested = false;
                self.play_waiting = false;
                self.play(cx, false);
            }
        }
        self.frame = Some(self.snapshot(cx, now_secs(), crate::local_time::offset_secs()));
    }

    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Go(view) => {
                    self.check = None;
                    cx.shell.go_to = Some(view);
                }
                Act::CancelWait => {
                    self.play_waiting = false;
                    cx.shell.play_requested = false;
                }
                Act::CancelCheck => self.check = None,
                Act::CheckAgain => {
                    // Read everything again and press Play for the person once the reads are in.
                    self.check = None;
                    self.state.config = Fetch::Idle;
                    cx.shell.play_requested = true;
                }
                Act::PlayAnyway => self.play(cx, true),
                Act::RunTest => {
                    self.check = None;
                    run_stability_test(cx);
                }
                Act::Revert => {
                    self.ask_revert(cx);
                }
                Act::NotNow => {
                    if let Some(setup) = self.setup() {
                        self.stability.dismiss(signature(&setup));
                        cx.shell.toast(BANNER_HIDDEN_TOAST);
                    }
                }
                Act::Copy(text) => ctx.copy_text(text),
                Act::OpenLog => {
                    if let Some(log) = raul_ui_service::failure_log::path().filter(|p| p.is_file())
                    {
                        ctx.open_url(egui::OpenUrl::new_tab(format!("file://{}", log.display())));
                    }
                }
            }
        }
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the snapshot is built once,
    /// and the slots draw it and act on what the person pressed.
    pub(super) fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(&ui.ctx().clone(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }

    /// The snapshot of this frame, taken out while a slot draws it.
    fn take_frame(&mut self) -> Option<Snapshot> {
        self.frame.take()
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Home,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        ui.push_id("home-bar", slots::bar);
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.take_frame() else {
            return;
        };
        let acts = Acts::default();
        slots::body(ui, &snap, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let t = *self.cx.tokens;
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            self.cx.shell.unsaved.as_mut(),
            View::Page(PageId::Home),
        );
    }
}
