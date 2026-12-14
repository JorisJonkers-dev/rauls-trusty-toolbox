// SPDX-License-Identifier: GPL-3.0-only
//! The page on show inside the frame: the shell hands the page the frame, the page puts itself in the frame's slots
//! (`Page::frame`), and the palette's task goes to the page it opened.

use super::App;
use super::frame::{self, FrameEvents, PageSlots, ShellView};
use crate::pages::{Page, PageCx};
use eframe::egui;
use raul_ui_model::pages::{Flow, PageId, View};

crate::texts!(TEXTS {
    TASK_NOT_NOW = "The page could not do that yet. Try again in a moment.";
});

/// How many frames a palette task the page could not take yet is offered to it before the person is told it did not
/// run: a page that is still reading its data takes it a frame or two later.
pub(super) const TASK_WAIT_FRAMES: u32 = 30;

/// Where a test finds what the page body's scroll area measured in its last frame.
#[cfg(test)]
pub(super) const PAGE_SCROLL_PROBE: &str = "page-scroll-probe";

/// What the page body's scroll area measured: its content height against the bottom of what the page drew.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) struct PageScroll {
    pub content_height: f32,
    pub drawn_bottom: f32,
    pub content_top: f32,
    pub viewport_height: f32,
}

impl App {
    /// Draws the frame with the page on show inside it and hands back what the person did in the frame.
    pub(super) fn draw_frame(&mut self, ui: &mut egui::Ui, shell: &ShellView) -> FrameEvents {
        let view = self.view;
        self.sync_active_profile();
        let tokens = self.tokens;
        let Some(page) = self.pages.iter_mut().find(|p| p.view() == view) else {
            return frame::show(ui, shell, &mut Blank);
        };
        let page: &mut dyn Page = page.as_mut();
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut self.shell,
            dialogs: &mut self.dialogs,
            jobs: &mut self.jobs,
            repaint: Some(ui.ctx().clone()),
        };
        Self::take_task(&mut self.task_wait, ui, page, view, &mut cx);
        page.frame(ui, shell, &mut cx)
    }

    /// The palette's task goes to the page it opened. A page that is still reading takes it a frame or two later;
    /// one that still cannot run it says so, so the action never vanishes without a word.
    pub(super) fn take_task(
        task_wait: &mut Option<(View, u32)>,
        ui: &mut egui::Ui,
        page: &mut dyn Page,
        view: View,
        cx: &mut PageCx<'_>,
    ) {
        let Some(task) = cx.shell.task.clone() else {
            return;
        };
        if page.palette_task(&task, cx) {
            cx.shell.task = None;
            *task_wait = None;
        } else {
            let waited = match task_wait {
                Some((for_view, frames)) if *for_view == view => (*frames).saturating_add(1),
                _ => 1,
            };
            if waited > TASK_WAIT_FRAMES {
                cx.shell.task = None;
                *task_wait = None;
                cx.shell.toast(TASK_NOT_NOW);
            } else {
                *task_wait = Some((view, waited));
                ui.ctx().request_repaint();
            }
        }
    }
}

/// No page: a view the registry does not hold draws an empty page area.
struct Blank;

impl PageSlots for Blank {
    fn bar(&mut self, _ui: &mut egui::Ui) {}
    fn body(&mut self, _ui: &mut egui::Ui) {}
    fn over(&mut self, _ui: &mut egui::Ui) {}
}

/// The page whose icon a view's header draws: a flow wears the icon of the page it belongs to.
pub(super) fn header_icon(view: View) -> PageId {
    match view {
        View::Page(page) => page,
        View::Flow(Flow::Setup) => PageId::Home,
        View::Flow(Flow::Ttw) => PageId::Mods,
    }
}
