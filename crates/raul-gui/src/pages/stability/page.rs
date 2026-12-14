// SPDX-License-Identifier: GPL-3.0-only
//! The Stability page in the frame's slots: it takes in what happened since the last frame, builds the snapshot once,
//! draws its bar and its body from it, and applies the [`Act`]s that come back.

use super::slots::{self, Acts};
use super::view::{self, Act, Inputs, Snapshot, Tab};
use super::{EXPORT_FILE, EXPORT_LOG_TITLE, EXPORT_TAG, StabilityPage, pace_ms};
use crate::pages::PageCx;
use eframe::egui;
use raul_core::stability::Setup;
use raul_ui_model::pages::mods_test::{Chip, Suite};
use raul_ui_service::stability::StabilityRequest;

/// What a run needs of the shell, read when the page builds its frame and when Run is pressed.
struct Prepared {
    /// The request the job takes; `None` without an Instance.
    request: Option<StabilityRequest>,
    /// The mod setup the run tests; `None` until the Mods page has read its list.
    setup: Option<Setup>,
    /// The setup the page shows: the shell's, or an empty one.
    shown: Setup,
    /// Why Run cannot start now.
    refuse: Option<&'static str>,
}

impl StabilityPage {
    /// What a run would take now.
    fn prepare(&self, cx: &PageCx<'_>) -> Prepared {
        // Until the Mods page has read its list there is no setup to test, and the refusal says which (A59).
        let setup = cx.shell.mod_setup.clone();
        let shown = setup.clone().unwrap_or(Setup {
            mods: Vec::new(),
            plugins: Vec::new(),
            ttw: false,
        });
        let request = cx.shell.instance.as_deref().map(|i| StabilityRequest {
            instance: Some(i.into()),
            profile: Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty()),
            ttw: shown.ttw,
            ms_per_cell: pace_ms(&self.state),
            suite: self.state.suite,
        });
        let busy = Self::busy(cx);
        let refuse = Self::cannot_start(setup.as_ref(), cx.shell.mod_read, request.is_some(), busy);
        Prepared {
            request,
            setup,
            shown,
            refuse,
        }
    }

    /// Run: starts the test of `suite` (the one the page holds without one), or says why it cannot start.
    fn run(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, suite: Option<Suite>) {
        if let Some(suite) = suite {
            self.state.suite = suite;
        }
        let Prepared {
            request,
            setup,
            refuse,
            ..
        } = self.prepare(cx);
        match refuse {
            Some(why) => self.refuse(ctx, why),
            None => {
                if let (Some(request), Some(setup)) = (request, setup) {
                    self.start_run(ctx, cx, &setup, request);
                }
            }
        }
    }

    /// Takes in what happened since the last frame, then builds the snapshot the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        if std::mem::take(&mut self.autostart) {
            // The Home banner and the palette ask for the test that counts.
            self.run(cx, ctx, Some(Suite::Extended));
        }
        self.take_export(cx);
        let Prepared { shown, refuse, .. } = self.prepare(cx);
        let chip = self.chip(&shown);
        self.shown_stable = match chip {
            Some(Chip::TestedStable) => Some(true),
            Some(Chip::NotTested) => Some(false),
            None => None,
        };
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
        self.frame = Some(view::snapshot(&Inputs {
            tab: self.tab,
            state: &self.state,
            chip,
            ttw: shown.ttw,
            refuse,
            refused: self.refused,
            running: self.job.is_some() && !self.stopping,
            estimate: self.estimate,
            now_ms,
            query: &self.state.query,
            only: self.only,
            list: &self.list,
            page: self.history_page,
            size: self.history_size,
            offset: crate::local_time::offset_secs(),
        }));
    }

    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Tab(tab) => self.tab = tab,
                Act::Run(suite) => self.run(cx, ctx, suite),
                Act::Cancel => self.stop_run(cx),
                Act::Export => {
                    let start = Some(raul_ui_model::pages::ttw::default_downloads(
                        cx.shell.home.as_deref(),
                    ));
                    let ask =
                        crate::picker::Ask::save(EXPORT_LOG_TITLE, EXPORT_FILE, &["txt"], start);
                    cx.shell.picker.ask(EXPORT_TAG, ask, Some(ctx.clone()));
                }
                Act::ShowCrash => {
                    self.tab = Tab::Log;
                    self.only = true;
                    self.state.query.clear();
                    self.state.view(None);
                }
                Act::Search(q) => self.state.query = q,
                Act::Only(only) => self.only = only,
                Act::ViewRun(run) => self.state.view(run),
                Act::Sort(list) => {
                    self.list = list;
                    self.history_page = 0;
                }
                Act::Page(page, size) => {
                    self.history_page = page;
                    self.history_size = size;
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
        self.update(ui.ctx(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }

    /// The snapshot of this frame, taken out while a slot draws it.
    fn take_frame(&mut self) -> Option<Snapshot> {
        self.frame.take()
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut StabilityPage,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.take_frame() else {
            return;
        };
        let acts = Acts::default();
        ui.push_id("stability-bar", |ui| slots::bar(ui, &snap.bar, &acts));
        self.page.frame = Some(snap);
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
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

    fn over(&mut self, _ui: &mut egui::Ui) {}
}
