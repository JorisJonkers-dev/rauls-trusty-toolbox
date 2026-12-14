// SPDX-License-Identifier: GPL-3.0-only
//! A page's hold on the app-wide change events (ADR-0032).
//!
//! A page keeps one [`Live`], and asks it each frame whether the topics it shows changed. It answers at most once per
//! [`raul_ui_service::bus::GAP`], only while the page says it is ready (its own read is not running), and for changes
//! of the Profile the page shows. When a change waits for the gap, the window is asked for the frame it may go in.
//! A page refreshes in place on an answer: it keeps its rows until the new ones are in, and its selection, scroll,
//! folds and search.

use crate::pages::PageCx;
use raul_ui_service::bus::{Bus, Subscription, Topic, Topics};

/// A page's subscription to the change events, made on its first use.
#[derive(Debug, Default, Clone)]
pub struct Live {
    sub: Option<Subscription>,
}

impl Live {
    /// The topics of `topics` that changed since the last answer, when the page may refresh now.
    pub fn poll(&mut self, cx: &PageCx<'_>, topics: &[Topic], ready: bool) -> Option<Topics> {
        let now = cx.shell.now;
        let sub = self.sub.get_or_insert_with(|| Subscription::new(topics));
        let due = sub.poll(cx.jobs.bus(), &cx.shell.active_profile, now, ready);
        if let (Some(wait), Some(ctx)) = (sub.wait(now), &cx.repaint) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        due
    }

    /// Skips what was published so far: the page just started a full read of its own, which shows it.
    pub fn catch_up(&mut self, bus: &Bus) {
        if let Some(sub) = &mut self.sub {
            sub.catch_up(bus);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::pages::ShellState;
    use raul_ui_service::bus::Change;

    struct Silent;
    impl raul_ui_service::Exec for Silent {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Err("not run".into())
        }
    }

    fn poll(
        live: &mut Live,
        jobs: &mut Jobs,
        shell: &mut ShellState,
        ready: bool,
    ) -> Option<Topics> {
        let tokens = crate::theme::Display::default().tokens();
        let cx = PageCx {
            tokens: &tokens,
            shell,
            dialogs: &mut crate::dialog::Dialogs::default(),
            jobs,
            repaint: Some(eframe::egui::Context::default()),
        };
        live.poll(&cx, &[Topic::Mods], ready)
    }

    #[test]
    fn a_page_hears_its_topics_coalesced_and_not_its_own_read() {
        let mut jobs = Jobs::new(std::sync::Arc::new(Silent));
        let mut shell = ShellState {
            active_profile: "Default".into(),
            ..ShellState::default()
        };
        let mut live = Live::default();
        assert_eq!(poll(&mut live, &mut jobs, &mut shell, true), None);
        jobs.bus()
            .publish(Change::new(Topic::Mods, Some("Default")));
        shell.now = 1.0;
        assert_eq!(
            poll(&mut live, &mut jobs, &mut shell, true),
            Some(Topics::of(&[Topic::Mods]))
        );
        jobs.bus().publish(Change::new(Topic::Mods, None));
        shell.now = 1.1;
        assert_eq!(
            poll(&mut live, &mut jobs, &mut shell, true),
            None,
            "inside the gap"
        );
        live.catch_up(jobs.bus());
        shell.now = 2.0;
        assert_eq!(
            poll(&mut live, &mut jobs, &mut shell, true),
            None,
            "the page's own read showed it"
        );
        jobs.bus().publish(Change::new(Topic::Mods, None));
        assert_eq!(poll(&mut live, &mut jobs, &mut shell, false), None, "busy");
        shell.now = 3.0;
        assert!(
            poll(&mut live, &mut jobs, &mut shell, true).is_some(),
            "kept until ready"
        );
    }
}
