// SPDX-License-Identifier: GPL-3.0-only
//! The Load order page in the frame's slots: it builds the view data once a frame, draws its bar, its body and what
//! floats over it from it, and acts on the [`Event`]s that come back.

use super::ui::{self, Events};
use super::view::{Do, Event, View};
use super::{Job, LIVE, LoadOrder, SWITCH_DIALOG};
use crate::dialog::Answer;
use crate::pages::parts::rec_snack::{BANNER_HIDDEN_TOAST, revert_to_stable, run_stability_test};
use crate::pages::parts::rec_snack;
use crate::pages::{PageCx, Untested};
use eframe::egui;
use raul_ui_model::pages::load_order::Phase;
use raul_ui_model::pages::{PageId, View as Where};

impl LoadOrder {
    /// The "Not tested yet" bar of the page: shown while the shell says the setup is untested and nobody has said "Not
    /// now" and no test runs; its flag says there is a stable version to go back to.
    fn snack(cx: &PageCx<'_>) -> Option<bool> {
        (cx.shell.untested == Untested::Shown && cx.shell.stability_running.is_none())
            .then_some(cx.shell.can_revert_stable)
    }

    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, events: Vec<Event>) {
        for event in events {
            self.apply_one(cx, event);
        }
    }

    fn apply_one(&mut self, cx: &mut PageCx<'_>, event: Event) {
        match event {
            Event::Do(Do::Cancel) => self.state.cancel_preview(),
            Event::Do(act) => {
                if let Some(job) = Self::job_of(act) {
                    self.run(cx, job);
                }
            }
            Event::Query(q) => self.state.query = q,
            Event::Filter(f) => self.state.filter = f,
            Event::Fold("base") => self.base_open = !self.base_open,
            Event::Fold(_) => self.ttw_open = !self.ttw_open,
            Event::Toggle(name, on) => {
                if let Some(instance) = self.state.instance.clone() {
                    self.switched(cx, &instance, name, on);
                }
            }
            Event::Place(name, to) => {
                self.moving = Some((name, to));
                self.run(cx, Job::Move);
            }
            Event::Snack(answer) => match answer {
                rec_snack::Answer::NotNow => {
                    cx.shell.untested = Untested::Dismissed;
                    cx.shell.toast(BANNER_HIDDEN_TOAST);
                }
                rec_snack::Answer::Revert => revert_to_stable(cx),
                rec_snack::Answer::Run => run_stability_test(cx),
            },
            Event::OpenSettings => cx.shell.go_to = Some(Where::Page(PageId::Settings)),
        }
    }

    /// Takes in what happened since the last frame, then builds the view the slots draw.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        self.keep_folds(ctx, &cx.shell.active_profile);
        let back = self.visits.returned(ctx);
        self.follow_instance(cx);
        if back && matches!(self.state.phase, Phase::Listed | Phase::Applied) {
            self.run(cx, Job::List);
        }
        self.take_answers(cx);
        let ready =
            matches!(self.state.phase, Phase::Listed | Phase::Applied) && self.pending.is_empty();
        if self.live.poll(cx, LIVE, ready).is_some() {
            self.run(cx, Job::Refresh);
        }
        self.untested = cx.shell.untested == Untested::Shown;
        // The answer counts only while the list rests as it was read, and for the plugin the dialog named.
        if let Some(answer) = cx.dialogs.take_answer(SWITCH_DIALOG) {
            if answer == Answer::Confirmed
                && matches!(self.state.phase, Phase::Listed | Phase::Applied)
            {
                self.run(cx, Job::Disable);
            } else {
                self.target = None;
            }
        }
        self.frame = Some(self.current_view(Self::snack(cx)));
    }

    /// Puts the keyboard focus back on the plugin that was moved, once its row is drawn again after the list is read.
    fn take_focus(&mut self, ui: &egui::Ui, view: &View) {
        let Some(name) = &self.refocus else {
            return;
        };
        let at_rest = matches!(self.state.phase, Phase::Listed | Phase::Applied);
        let drawn = match &view.body {
            super::view::BodyView::List(list) => list
                .plugins
                .as_ref()
                .is_some_and(|p| p.rows.iter().any(|r| r.name == *name)),
            super::view::BodyView::NoInstance => false,
        };
        if at_rest && drawn {
            ui.memory_mut(|m| m.request_focus(ui::plugin_key(name)));
            self.refocus = None;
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
        // after it, or a row loses the keyboard focus when the bar changes.
        ui.push_id("load-bar", |ui| ui::bar(ui, &view.bar, &events));
        self.frame = Some(view);
        self.apply(cx, events.take());
    }

    fn body(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = Events::default();
        let mut scratch = std::mem::take(&mut self.scratch);
        ui::body(ui, &view, &mut scratch, &events);
        self.scratch = scratch;
        if cx
            .shell
            .unsaved
            .as_ref()
            .is_some_and(|u| !u.changes().is_empty() && !u.is_dismissed())
        {
            ui.add_space(ui::BAR_ROOM);
        }
        self.take_focus(ui, &view);
        self.frame = Some(view);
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
            Where::Page(PageId::LoadOrder),
        );
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut LoadOrder,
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
        LoadOrder::over(ui, self.cx);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CURRENT, INSTANCE, listed, preview};
    use super::*;
    use crate::jobs::Jobs;
    use crate::pages::ShellState;
    use raul_ui_model::pages::load_order::{Filter, Place, State};
    use std::sync::Arc;

    struct Silent;

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Err("not asked".to_owned())
        }
    }

    /// The page in `state`, with an Instance, handed to `act` with the context a frame gives it.
    fn acting<R>(
        state: State,
        act: impl FnOnce(&mut LoadOrder, &mut PageCx<'_>) -> R,
    ) -> (R, ShellState) {
        let t = crate::theme::DARK;
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Silent)).scripted(&[]);
        let mut page = LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        });
        let out = {
            let mut cx = PageCx {
                tokens: &t,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            act(&mut page, &mut cx)
        };
        (out, shell)
    }

    #[test]
    fn the_search_the_filter_and_the_folds_are_the_pages_to_change() {
        let ((), _shell) = acting(listed(CURRENT), |page, cx| {
            page.apply(
                cx,
                vec![
                    Event::Query("radio".into()),
                    Event::Filter(Filter::OutOfOrder),
                    Event::Fold("base"),
                    Event::Fold("ttw"),
                    Event::Fold("ttw"),
                ],
            );
            assert_eq!(page.state.query, "radio");
            assert_eq!(page.state.filter, Filter::OutOfOrder);
            assert!(page.base_open && !page.ttw_open);
        });
    }

    #[test]
    fn cancel_leaves_the_preview_and_sort_starts_one() {
        acting(preview(), |page, cx| {
            page.apply(cx, vec![Event::Do(Do::Cancel)]);
            assert_eq!(page.state.phase, Phase::Listed);
            page.apply(cx, vec![Event::Do(Do::Sort)]);
            assert_eq!(page.state.phase, Phase::Sorting);
        });
    }

    #[test]
    fn a_move_asks_for_the_command_and_a_switch_for_the_change() {
        acting(listed(CURRENT), |page, cx| {
            page.apply(
                cx,
                vec![Event::Place(
                    "SampleRadio.esp".into(),
                    Place::Before("SampleLighting.esp".into()),
                )],
            );
            assert_eq!(page.state.phase, Phase::Changing);
            assert!(page.moving.is_some());
        });
        acting(listed(CURRENT), |page, cx| {
            page.apply(cx, vec![Event::Toggle("SampleRadio.esp".into(), true)]);
            assert_eq!(page.state.phase, Phase::Changing);
            assert_eq!(page.target.as_deref(), Some("SampleRadio.esp"));
        });
    }

    #[test]
    fn turning_the_stub_of_a_packed_lod_off_asks_before_it_changes_anything() {
        let stub = raul_drivers::lod::PACKED_PLUGIN;
        acting(listed(&[stub]), |page, cx| {
            page.apply(cx, vec![Event::Toggle(stub.into(), false)]);
            assert_eq!(
                page.state.phase,
                Phase::Listed,
                "nothing runs before the answer"
            );
            assert!(cx.dialogs.is_open());
        });
    }

    #[test]
    fn not_now_hides_the_bar_with_a_toast_and_settings_opens_from_the_empty_page() {
        let ((), shell) = acting(listed(CURRENT), |page, cx| {
            cx.shell.untested = Untested::Shown;
            page.apply(
                cx,
                vec![Event::Snack(rec_snack::Answer::NotNow), Event::OpenSettings],
            );
        });
        assert_eq!(shell.untested, Untested::Dismissed);
        assert_eq!(shell.go_to, Some(Where::Page(PageId::Settings)));
    }

    #[test]
    fn the_bar_is_offered_only_while_untested_and_no_test_runs() {
        let (snack, _) = acting(listed(CURRENT), |_, cx| {
            let none = LoadOrder::snack(cx);
            cx.shell.untested = Untested::Shown;
            cx.shell.can_revert_stable = true;
            (none, LoadOrder::snack(cx))
        });
        assert_eq!(snack, (None, Some(true)));
    }

    #[test]
    fn the_moved_plugin_takes_the_keyboard_once_the_list_is_read_again() {
        let (mut page, view) = {
            let page = LoadOrder::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..listed(CURRENT)
            });
            let view = page.current_view(None);
            (page, view)
        };
        page.refocus = Some("SampleRadio.esp".into());
        crate::ui::testing::probe(|ui| page.take_focus(ui, &view));
        assert_eq!(page.refocus, None);
        // A plugin that is not on the page keeps the wish until it is.
        page.refocus = Some("Gone.esp".into());
        crate::ui::testing::probe(|ui| page.take_focus(ui, &view));
        assert_eq!(page.refocus.as_deref(), Some("Gone.esp"));
        let none = LoadOrder::with(State::default()).current_view(None);
        crate::ui::testing::probe(|ui| page.take_focus(ui, &none));
        assert_eq!(page.refocus.as_deref(), Some("Gone.esp"));
    }
}
