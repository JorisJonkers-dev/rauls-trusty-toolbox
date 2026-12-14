// SPDX-License-Identifier: GPL-3.0-only
//! The Benchmarks page in the frame's slots: it takes in what happened since the last frame, builds the snapshot once,
//! draws its bar and its body from it, and applies the [`Act`]s that come back.

use super::ui::{self, Acts};
use super::view::{self, Act, Inputs, Pick, Snapshot};
use super::{BENCHMARK_HOVER, BenchmarksPage};
use crate::pages::PageCx;
use eframe::egui;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::benchmark::{BenchmarkRequest, RunSettings};

/// What a run needs of the shell, read when the page builds its frame and when Run is pressed.
struct Prepared {
    /// The request the job takes; `None` without an Instance.
    request: Option<BenchmarkRequest>,
    /// The mod setup the run measures; `None` until the Mods page has read its list.
    setup: Option<raul_core::stability::Setup>,
    /// What the result records of the settings.
    recorded: Option<RunSettings>,
    /// Why Run cannot start now.
    refuse: Option<&'static str>,
}

impl BenchmarksPage {
    /// What a run would take now.
    fn prepare(&self, cx: &PageCx<'_>) -> Prepared {
        let profile = cx.shell.active_profile.clone();
        let window = self.window.unwrap_or_default();
        // What the run takes: the custom settings, or none, which is the same as the game settings.
        let game = cx.shell.game_settings.clone();
        let choice = self.bench.choice.clone();
        let for_run = choice.for_run(&game.clone().unwrap_or_default());
        // What the result records: known for custom settings, and for the game settings once the page that has them has
        // read them; a run never says what it did not know.
        let recorded = (choice.custom || game.is_some())
            .then(|| choice.recorded(&game.clone().unwrap_or_default()));
        let request = cx.shell.instance.as_deref().map(|i| BenchmarkRequest {
            instance: Some(i.into()),
            profile: Some(profile).filter(|p| !p.is_empty()),
            window: Some(window),
            settings: for_run,
        });
        // Until the Mods page has read its list there is no setup to measure, and the refusal says which (A59).
        let setup = cx.shell.mod_setup.clone();
        let busy = crate::pages::mods_test::game_busy(cx.jobs, cx.shell);
        let refuse = Self::cannot_start(setup.as_ref(), cx.shell.mod_read, request.is_some(), busy);
        Prepared {
            request,
            setup,
            recorded,
            refuse,
        }
    }

    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, acts: Vec<Act>) {
        for act in acts {
            self.apply_one(cx, ctx, act);
        }
    }

    fn apply_one(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context, act: Act) {
        match act {
            Act::Tab(tab) => self.tab = tab,
            Act::Run => self.run(cx, ctx),
            Act::Cancel => self.stop(cx),
            Act::Pick(Pick::Window(window)) => {
                if self.window != Some(window) {
                    self.window = Some(window);
                    self.window_changed = true;
                }
            }
            Act::Pick(Pick::Custom(custom)) => {
                if self.bench.choice.custom != custom {
                    self.bench.choice.custom = custom;
                    if custom {
                        // Custom starts from what the game settings are now.
                        let start =
                            view::custom_values(&self.bench, cx.shell.game_settings.as_ref());
                        self.bench.choice.values = Some(start);
                    }
                }
            }
            Act::Sort(list) => {
                self.list = list;
                self.history_page = 0;
            }
            Act::Page(page, size) => {
                self.history_page = page;
                self.history_size = size;
            }
            Act::OpenGameSettings => cx.shell.go_to = Some(View::Page(PageId::GameSettings)),
            Act::Edit(values) => {
                if self.bench.choice.custom && self.bench.choice.values.as_ref() != Some(&values) {
                    self.bench.choice.values = Some(values);
                }
            }
        }
    }

    /// Run: starts the benchmark, or says why it cannot start.
    fn run(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context) {
        let Prepared {
            request,
            setup,
            recorded,
            refuse,
        } = self.prepare(cx);
        match request {
            Some(request) => {
                if let Some(why) = refuse {
                    self.state.error = Some(why.to_owned());
                } else if let Some(setup) = setup {
                    self.start(ctx, cx, setup, recorded, &request);
                }
            }
            None => self.state.error = Some(BENCHMARK_HOVER.to_owned()),
        }
    }

    /// Takes in what happened since the last frame, then builds the snapshot the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let window = self.sync_window(cx);
        if std::mem::take(&mut self.autostart) {
            self.run(cx, ctx);
        }
        let refuse = self.prepare(cx).refuse;
        let profile = cx.shell.active_profile.clone();
        let game = cx.shell.game_settings.clone();
        let live = self.live.clone();
        let error = self.state.error.clone();
        self.frame = Some(view::snapshot(&Inputs {
            tab: self.tab,
            profile: &profile,
            record: &self.bench,
            running: self.state.running,
            elapsed: self.started.map_or(0, |at| at.elapsed().as_secs()),
            places: self.places,
            live: live.as_deref(),
            error: error.as_deref(),
            window,
            refuse,
            game: game.as_ref(),
            list: &self.list,
            page: self.history_page,
            size: self.history_size,
        }));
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
    page: &'a mut BenchmarksPage,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.take_frame() else {
            return;
        };
        let acts = Acts::default();
        ui.push_id("benchmarks-bar", |ui| ui::bar(ui, &snap.bar, &acts));
        self.page.frame = Some(snap);
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.take_frame() else {
            return;
        };
        let acts = Acts::default();
        ui::body(ui, &snap.body, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, &ui.ctx().clone(), acts.take());
    }

    fn over(&mut self, _ui: &mut egui::Ui) {}
}
