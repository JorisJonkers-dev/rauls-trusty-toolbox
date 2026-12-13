// SPDX-License-Identifier: GPL-3.0-only
//! The Installed page in the frame's slots: it builds the view data once a frame, draws its bar, its body and its
//! dialogs from it, and acts on the [`Event`]s that come back.

use super::view::{Answer, DialogView, Event, GroupAction, MANAGED_FOLD, RowAction, View};
use super::{Ask, BANNER_HIDDEN_TOAST, GroupFilter, Job, Mods, Phase, SeparatorOp, Stage, ui};
use crate::pages::parts::rec_snack;
use crate::pages::{PageCx, Untested};
use eframe::egui;
use raul_ui_model::mod_groups as grouping;
use raul_ui_model::pages::{Flow, PageId, View as Where};

impl Mods {
    /// The "Not tested yet" bar of the page: shown while the shell says the setup is untested and nobody has said "Not
    /// now" and no test runs; its flag says there is a stable version to go back to.
    fn snack(cx: &PageCx<'_>) -> Option<bool> {
        (cx.shell.untested == Untested::Shown && cx.shell.stability_running.is_none())
            .then_some(cx.shell.can_revert_stable)
    }

    /// The dialog the page has open, as the view says it.
    fn dialog_view(&self) -> Option<DialogView> {
        Some(match self.ask.as_ref()? {
            Ask::Remove { confirm, .. } => DialogView::Remove(confirm.clone()),
            Ask::Group { confirm, .. } => DialogView::Group(confirm.clone()),
            Ask::Others(confirm) => DialogView::Others(confirm.clone()),
            Ask::Name { .. } => DialogView::Name,
        })
    }

    /// The view of this frame; the bar, the body and the dialogs are drawn from it.
    pub(super) fn current_view(&self, cx: &PageCx<'_>) -> View {
        self.view_data(Self::snack(cx), self.dialog_view())
    }

    /// Does what the person did.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, events: Vec<Event>) {
        for event in events {
            self.apply_one(cx, event);
        }
    }

    fn fold(&mut self, key: &str) {
        if key == MANAGED_FOLD {
            self.builtin_open = !self.builtin_open;
        } else {
            let open = self.is_open(key);
            self.folds.insert(key.to_owned(), !open);
        }
    }

    fn step_group(&mut self, cx: &mut PageCx<'_>, title: &str, up: bool) {
        if let Some(to) = self.groups().spot_step(title, if up { -1 } else { 1 }) {
            self.group_op(
                cx,
                &SeparatorOp::Move {
                    label: title.to_owned(),
                    to,
                },
            );
        }
    }

    fn step_row(&mut self, cx: &mut PageCx<'_>, name: &str, up: bool) {
        if let Some(to) = self.state.step(name, up) {
            self.place_at(cx, name, to);
        }
    }

    #[allow(clippy::too_many_lines)] // one match over every event of the page
    fn apply_one(&mut self, cx: &mut PageCx<'_>, event: Event) {
        let instance = self.state.instance.clone().unwrap_or_default();
        match event {
            Event::Install => {
                if let Some(instance) = self.state.instance.clone() {
                    self.install.open(&instance, cx.shell.home.as_deref());
                }
            }
            Event::Undo => self.run(cx, Job::Undo),
            Event::Snack(answer) => match answer {
                rec_snack::Answer::NotNow => {
                    cx.shell.untested = Untested::Dismissed;
                    cx.shell.toast(BANNER_HIDDEN_TOAST);
                }
                rec_snack::Answer::Revert => super::revert_to_stable(cx),
                rec_snack::Answer::Run => super::run_stability_test(cx),
            },
            Event::Query(q) => self.state.query = q,
            Event::Filter(f) => self.filter = f,
            Event::ClearFilters => {
                self.state.clear_filter();
                self.filter = GroupFilter::All;
            }
            Event::Open(name) => {
                if self.state.selected.as_deref() == Some(name.as_str()) {
                    self.state.selected = None;
                } else {
                    self.state.select(&name);
                }
            }
            Event::Toggle(name, on) => {
                let job = if on { Job::Enable } else { Job::Disable };
                self.change(cx, job, name, 0);
            }
            Event::Fold(key) => self.fold(&key),
            Event::GroupSwitch(title) => self.toggle_group(&title),
            Event::GroupMenu(title, action) => match action {
                GroupAction::Rename => self.start_edit(Some(title)),
                GroupAction::Up => self.step_group(cx, &title, true),
                GroupAction::Down => self.step_group(cx, &title, false),
                GroupAction::Delete => {
                    let note = self.groups().delete_note(&title).unwrap_or_default();
                    self.ask = Some(Ask::Group {
                        confirm: super::confirm::Confirm {
                            title: grouping::delete_title(&title),
                            text: note,
                            more: Vec::new(),
                            ok: grouping::DELETE_OK.to_owned(),
                            danger: true,
                        },
                        label: title,
                    });
                }
            },
            Event::RowMenu(name, action) => match action {
                RowAction::Up => self.step_row(cx, &name, true),
                RowAction::Down => self.step_row(cx, &name, false),
                RowAction::ToGroup(group) => self.drop_mod(cx, &name, &group),
                RowAction::ToNewGroup => {
                    self.new_home = Some(name);
                    self.start_edit(None);
                }
                RowAction::Delete => self.ask_remove(&instance, &name, false),
            },
            Event::DeleteGenerated(name) => self.ask_remove(&instance, &name, true),
            Event::Regenerate => cx.shell.go_to = Some(Where::Page(PageId::Lod)),
            Event::InstallTtw => cx.shell.go_to = Some(Where::Flow(Flow::Ttw)),
            Event::Adopt(name) => self.adopt(cx, &name),
            Event::NewGroup => self.start_edit(None),
            Event::Place(name, to) => self.place_at(cx, &name, to),
            Event::DropMod(name, group) => self.drop_mod(cx, &name, &group),
            Event::DropGroup(name, onto) => self.drop_group(cx, &name, &onto),
            Event::MoveGroup(title, up) => self.step_group(cx, &title, up),
            Event::OpenSettings => cx.shell.go_to = Some(Where::Page(PageId::Settings)),
            Event::Answer(answer) => self.answered(cx, answer),
        }
    }

    /// What the open dialog was answered. The name dialog stays open when its name is refused.
    fn answered(&mut self, cx: &mut PageCx<'_>, answer: Answer) {
        let Some(ask) = self.ask.take() else {
            return;
        };
        let ok = answer == Answer::Ok;
        match ask {
            Ask::Remove { name, .. } => {
                if ok
                    && self.state.phase == Phase::Listed
                    && self.state.mods.iter().any(|m| m.name == name)
                {
                    self.change(cx, Job::Remove, name, 0);
                }
            }
            Ask::Group { label, .. } => {
                if ok {
                    self.group_op(cx, &SeparatorOp::Remove { label });
                }
            }
            Ask::Others(_) => match std::mem::take(&mut self.stage) {
                Stage::Confirming(planned) if ok => {
                    self.stage = Stage::Running(planned);
                    self.run(cx, Job::Apply);
                }
                Stage::Confirming(_) => {}
                other => self.stage = other,
            },
            Ask::Name { target } => {
                if ok {
                    self.ask = Some(Ask::Name { target });
                    self.finish_edit(cx);
                } else {
                    self.scratch.name = None;
                    self.new_home = None;
                }
            }
        }
    }

    /// Puts the keyboard focus on the group or Mod a change asked for, once its row is drawn.
    fn take_focus(&mut self, ui: &egui::Ui, view: &View) {
        let Some((name, pass)) = &self.focus_next else {
            return;
        };
        if *pass >= ui.ctx().cumulative_pass_nr() {
            return;
        }
        let key = match &view.body {
            super::view::BodyView::List(list) if list.groups.iter().any(|g| g.title == *name) => {
                ui::group_key(name)
            }
            _ => ui::mod_key(name),
        };
        ui.memory_mut(|m| m.request_focus(key));
        self.focus_next = None;
    }
}

impl Mods {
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

    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        self.keep_folds(ctx, &cx.shell.active_profile);
        let back = self.visits.returned(ctx);
        self.follow_instance(cx);
        if back && self.state.phase == Phase::Listed {
            self.read(cx);
        }
        self.take_answers(cx);
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        self.run_queue(cx);
        self.move_into_new_group(cx);
        if !self.queue.is_empty() {
            ctx.request_repaint();
        }
        self.install.follow_profile(self.wanted.clone());
        self.frame = Some(self.current_view(cx));
    }

    fn bar(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = ui::Events::default();
        let refocus = self.install.take_refocus();
        // A scope of its own: what the bar draws (a status that comes and goes) must not shift the ids of the body
        // after it, or a row loses the keyboard focus when the bar changes.
        let install = ui
            .push_id("mods-bar", |ui| ui::bar(ui, &view.bar, refocus, &events))
            .inner;
        if let Some(id) = install {
            self.install.opened_by(id);
        }
        self.frame = Some(view);
        self.apply(cx, events.take());
    }

    fn body(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = ui::Events::default();
        ui::body(ui, &view, &mut self.scratch, Self::snack(cx), &events);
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

    fn over(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(view) = self.frame.take() else {
            return;
        };
        let events = ui::Events::default();
        if let Some(dialog) = &view.dialog {
            ui::over(ui, dialog, &mut self.scratch, &events);
        }
        let t = *cx.tokens;
        let full = ui.max_rect();
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            cx.shell.unsaved.as_mut(),
            Where::Page(PageId::Mods),
        );
        if let Some(instance) = self.state.instance.clone() {
            let groups = self.groups();
            self.install.ui(ui, cx, &instance, &groups);
        }
        self.apply(cx, events.take());
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Mods,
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
        self.page.over(ui, self.cx);
    }
}
