// SPDX-License-Identifier: GPL-3.0-only
//! A page that is not built from `crate::ui` yet, inside the new page container: its old header (title, state line,
//! status pill) as the page's bar, its old body in the page's scrolling body, and its old action bar and the changes
//! bar over it. Each page's own port replaces this with a page built from `crate::ui` and deletes its old code.

use super::App;
use super::frame::{self, FrameEvents, PageSlots, ShellView};
use crate::catalogue as msg;
use crate::icons::Icon;
use crate::layout::PAGE_END_ROOM;
use crate::pages::{NavFacts, Page, PageCx, Ported};
use crate::theme::Tokens;
use crate::ui::tokens;
use crate::widgets;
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
        let tokens = self.tokens;
        let view = self.view;
        let facts = self.facts();
        self.sync_active_profile();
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
        if let Some(ported) = page.ported() {
            ported.update(ui.ctx(), &mut cx);
            return frame::show(ui, shell, &mut PortedSlots { page: ported, cx });
        }
        let mut slots = Legacy {
            page,
            cx,
            view,
            facts,
            tokens,
            shown_line: None,
        };
        let events = frame::show(ui, shell, &mut slots);
        // The header is drawn before the page, so a state the page changed while drawing shows in the next frame:
        // ask for it, or the line under the title keeps the old state until the person moves the mouse.
        if slots
            .shown_line
            .is_some_and(|line| slots.page.state_line() != line)
        {
            ui.ctx().request_repaint();
        }
        events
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

/// A ported page in the frame's slots: it draws its own bar, body and what floats over it.
struct PortedSlots<'a, 'b> {
    page: &'a mut dyn Ported,
    cx: PageCx<'b>,
}

impl PageSlots for PortedSlots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        self.page.bar(ui, &mut self.cx);
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        self.page.body(ui, &mut self.cx);
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        self.page.over(ui, &mut self.cx);
    }
}

/// An old page in the frame's slots.
struct Legacy<'a, 'b> {
    page: &'a mut dyn Page,
    cx: PageCx<'b>,
    view: View,
    facts: NavFacts,
    tokens: Tokens,
    /// The state line the header showed, so a change the page made while drawing is drawn again.
    shown_line: Option<String>,
}

impl PageSlots for Legacy<'_, '_> {
    /// The page's header (product rule 7: title and one status phrase; the page's buttons are in the action bar), and
    /// what the page pins under it. The wizard has no header: the step bar is its own.
    fn bar(&mut self, ui: &mut egui::Ui) {
        let view = self.view;
        let line = self.page.state_line();
        if view == View::Flow(Flow::Setup) {
            ui.add_space((crate::layout::WIZARD_MARGIN_TOP - tokens::PAD).max(0.0));
        } else {
            let parts = self.page.state_parts();
            widgets::page_header(
                ui,
                &widgets::PageHeader {
                    page: header_icon(view),
                    icon: match view {
                        View::Flow(Flow::Ttw) => Some(Icon::Ttw),
                        // The fine-tune page wears the sliders, the demo's `farset` header.
                        View::Flow(Flow::LodSettings) => Some(Icon::Sliders),
                        _ => None,
                    },
                    parts: &parts,
                    title: self.page.title(),
                    sub: &line,
                    status: self.page.state_tone(),
                    // While a test runs the Stability tests page says so in its one chip.
                    pill: if view == View::Page(PageId::Stability)
                        && self.cx.shell.stability_running.is_some()
                        && self.facts.enabled_mods.is_some_and(|n| n > 0)
                    {
                        Some((widgets::Tone::Warn, crate::pages::mods_test::TESTING_NOW))
                    } else {
                        header_pill(view, &self.facts)
                    },
                },
            );
            ui.add_space(crate::layout::HEADER_GAP);
        }
        self.page.pinned(ui, &mut self.cx);
        // An old page keeps its own gaps: the header's and the step bar's, not the gap the page container puts after
        // its bar.
        ui.add_space(-tokens::GAP);
        self.shown_line = Some(line);
    }

    /// The page's own view. Where the room of the page ends is measured from the viewport and not from the scrolled
    /// content, so a page that fills the window never feeds its own height back into the scroll area.
    fn body(&mut self, ui: &mut egui::Ui) {
        // The old pages lay themselves out with the window's spacing, not the gap of the new page's body.
        ui.spacing_mut().item_spacing = ui.global_style().spacing.item_spacing;
        let bar = crate::layout::ABAR_BOTTOM + crate::layout::ABAR_HEIGHT;
        let viewport = ui.clip_rect().height();
        let top = ui.max_rect().top();
        crate::layout::set_page_bottom(ui.ctx(), top + viewport - bar);
        let drawn = ui.scope(|ui| self.page.ui(ui, &mut self.cx)).response.rect;
        // The room after the last block is for scrolling it clear of the action bar. A page whose last block ends
        // above the bar has no use for it, so it does not scroll into empty space. The item spacing comes before
        // the space.
        if drawn.bottom() - top > viewport - bar {
            ui.add_space((PAGE_END_ROOM - ui.spacing().item_spacing.y).max(0.0));
        }
        #[cfg(test)]
        {
            let probe = PageScroll {
                content_height: ui.min_rect().height(),
                drawn_bottom: drawn.bottom(),
                content_top: top,
                viewport_height: viewport,
            };
            ui.data_mut(|d| d.insert_temp(egui::Id::unique(PAGE_SCROLL_PROBE), probe));
        }
    }

    /// The page's action bar, and the changes bar over the page.
    fn over(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let t = self.tokens;
        let (page, cx) = (&mut *self.page, &mut self.cx);
        let action = widgets::action_bar(ui, full, &t, |ui| page.tools(ui, cx));
        crate::changes::bar(ui, full, &t, action, cx.shell.unsaved.as_mut(), self.view);
    }

    fn column(&self) -> Option<f32> {
        (self.view == View::Flow(Flow::Setup)).then_some(crate::layout::WIZARD_WIDTH)
    }
}

/// The status pill at the right of a page header: "Not tested yet" on the pages about the mod setup once a mod is
/// switched on, or "Tested stable" when the Mods page reports that this exact setup passed a stability test.
pub fn header_pill(view: View, facts: &NavFacts) -> Option<(widgets::Tone, &'static str)> {
    let about_setup = matches!(
        view,
        View::Page(PageId::Mods | PageId::LoadOrder | PageId::Stability)
    );
    if !(about_setup && facts.enabled_mods.is_some_and(|n| n > 0)) {
        return None;
    }
    if facts.known_stable == Some(true) {
        Some((widgets::Tone::Ok, msg::TESTED_STABLE))
    } else {
        Some((widgets::Tone::Warn, msg::NOT_TESTED_YET))
    }
}

/// The page whose icon a view's header draws: a flow wears the icon of the page it belongs to.
pub(super) fn header_icon(view: View) -> PageId {
    match view {
        View::Page(page) => page,
        View::Flow(Flow::Setup) => PageId::Home,
        View::Flow(Flow::Ttw) => PageId::Mods,
        View::Flow(Flow::LodSettings) => PageId::Lod,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::Tone;

    #[test]
    fn the_pill_shows_for_the_setup_pages_once_a_mod_is_on() {
        let on = NavFacts {
            enabled_mods: Some(3),
            ..NavFacts::default()
        };
        let off = NavFacts {
            enabled_mods: Some(0),
            ..NavFacts::default()
        };
        let want = Some((Tone::Warn, msg::NOT_TESTED_YET));
        assert_eq!(header_pill(View::Page(PageId::Mods), &on), want);
        assert_eq!(header_pill(View::Page(PageId::LoadOrder), &on), want);
        assert_eq!(header_pill(View::Page(PageId::Stability), &on), want);
        assert_eq!(header_pill(View::Page(PageId::Lod), &on), None);
        assert_eq!(header_pill(View::Page(PageId::Mods), &off), None);
        assert_eq!(
            header_pill(View::Page(PageId::Mods), &NavFacts::default()),
            None
        );
        let stable = NavFacts {
            known_stable: Some(true),
            ..on
        };
        let want = Some((Tone::Ok, msg::TESTED_STABLE));
        assert_eq!(header_pill(View::Page(PageId::Mods), &stable), want);
        let untested = NavFacts {
            known_stable: Some(false),
            ..stable
        };
        assert_eq!(
            header_pill(View::Page(PageId::Mods), &untested),
            Some((Tone::Warn, msg::NOT_TESTED_YET))
        );
    }
}
