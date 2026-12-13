// SPDX-License-Identifier: GPL-3.0-only
//! Quitting: every way the window ends stops what runs first. The close of the window asks when something would be
//! stopped; a signal stops without asking; the window closes once the jobs have ended or a wait has passed.

use super::App;
use crate::dialog::{Answer, Dialog};
use crate::pages::PageCx;
use eframe::egui;
use raul_ui_model::job::{JobId, JobState};

crate::texts!(TEXTS {
    QUIT_TITLE = "Quit Raul’s Toolbox?";
    QUIT_ACTION = "Quit and stop";
    QUIT_THE_GAME = "The game";
    QUIT_STOPPING = "Stopping before it quits";
});

/// The id of the dialog that asks before a quit stops running jobs.
pub(super) const QUIT_ASK: &str = "quit-running";

/// How long a quit waits for the jobs to end before it closes anyway: the runner's own grace plus a moment. What is
/// still running then ends by itself, each program watching the window ([`raul_runner::exit_with_owner`]).
pub(super) const QUIT_WAIT: std::time::Duration = std::time::Duration::from_secs(8);

/// Where a quit stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Quit {
    /// No quit was asked.
    #[default]
    Idle,
    /// The dialog asks whether to stop the running jobs and quit.
    Asking,
    /// The jobs were asked to stop since this instant; the window closes when they have ended.
    Stopping(std::time::Instant),
    /// The window may close now.
    Closing,
}

/// What the quit dialog says: what runs and what the quit does to it.
pub fn quit_body(running: &[String]) -> String {
    let what = match running {
        [one] => format!("{one} is running."),
        many => format!("{} jobs are running.", many.len()),
    };
    let them = if running.len() == 1 { "it" } else { "them" };
    format!("{what} Quit and stop {them}? A stopped run is kept as interrupted.")
}

impl App {
    /// What the window would stop if it quit now: the names of the long jobs and of the game.
    pub(super) fn quit_running(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .pages
            .iter()
            .flat_map(|p| p.running_jobs())
            .filter(|j| !self.jobs.is_over(j.id))
            .map(|j| j.label.to_owned())
            .collect();
        if self.shell.playing_since.is_some() || self.shell.starting_game {
            names.push(QUIT_THE_GAME.to_owned());
        }
        names
    }

    /// Stops everything that runs: every long job a page lists, the game, and any other job of the table. The jobs end
    /// on their own threads (a program is asked to end, then forced after the runner's grace); the window waits for
    /// them in [`App::quit_flow`].
    pub(super) fn stop_everything(&mut self, ctx: &egui::Context) {
        let tokens = self.tokens;
        for page in &mut self.pages {
            page.quitting();
            let ids: Vec<JobId> = page.running_jobs().iter().map(|j| j.id).collect();
            for id in ids {
                let mut cx = PageCx {
                    tokens: &tokens,
                    shell: &mut self.shell,
                    dialogs: &mut self.dialogs,
                    jobs: &mut self.jobs,
                    repaint: Some(ctx.clone()),
                };
                page.cancel_running(id, &mut cx);
            }
        }
        // Whatever a page did not list (an install, a check): the table's own Cancel.
        let rest: Vec<JobId> = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| matches!(j.state, JobState::Running) && j.cancellable)
            .map(|j| j.id)
            .collect();
        for id in rest {
            let _ = self.jobs.cancel(id);
        }
        if self.shell.playing_since.is_some() {
            // Home sends `raul run stop`, which lets the game flush its saves.
            self.shell.stop_requested = true;
        }
        self.shell.status = Some(QUIT_STOPPING.to_owned());
        ctx.request_repaint();
    }

    /// Whether nothing the quit stops runs any more.
    pub(super) fn quiet(&self) -> bool {
        self.jobs.in_flight() == 0
            && self.shell.playing_since.is_none()
            && self.quit_running().is_empty()
    }

    /// Quitting in any way stops every running job first. The close of the window (the button, Alt+F4) asks when
    /// something would be stopped; a signal (SIGTERM, SIGINT, a logout) stops without asking. The window closes once
    /// the jobs have ended, or [`QUIT_WAIT`] has passed.
    pub(super) fn quit_flow(&mut self, ctx: &egui::Context) {
        let asked = ctx.input(|i| i.viewport().close_requested());
        if crate::signalled() && !matches!(self.quit, Quit::Stopping(_) | Quit::Closing) {
            if self.quit == Quit::Asking {
                self.dialogs.answer(Answer::Closed);
                let _ = self.dialogs.take_answer(QUIT_ASK);
            }
            self.start_stopping(ctx);
            return;
        }
        match self.quit {
            Quit::Idle if asked => {
                let running = self.quit_running();
                if running.is_empty() {
                    self.quit = Quit::Closing;
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.dialogs.open(
                        Dialog::confirm(QUIT_ASK, QUIT_TITLE, quit_body(&running), QUIT_ACTION)
                            .danger(),
                    );
                    self.quit = Quit::Asking;
                }
            }
            Quit::Asking => match self.dialogs.take_answer(QUIT_ASK) {
                Some(Answer::Confirmed) => self.start_stopping(ctx),
                Some(Answer::Closed) => self.quit = Quit::Idle,
                None => {
                    if asked {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    }
                }
            },
            Quit::Stopping(since) => {
                if asked {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                if self.quiet() || since.elapsed() >= QUIT_WAIT {
                    self.quit = Quit::Closing;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
            Quit::Idle | Quit::Closing => {}
        }
    }

    /// Starts the stop that a quit begins with.
    pub(super) fn start_stopping(&mut self, ctx: &egui::Context) {
        self.quit = Quit::Stopping(std::time::Instant::now());
        self.stop_everything(ctx);
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        ctx.request_repaint();
    }

    /// Whether a quit is under way (a test reads it).
    #[must_use]
    pub fn quitting(&self) -> bool {
        matches!(self.quit, Quit::Stopping(_) | Quit::Closing)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_quit_dialog_names_what_it_stops() {
        let one = super::quit_body(&["Stability test".to_owned()]);
        assert!(one.starts_with("Stability test is running."), "{one}");
        assert!(one.contains("stop it?"));
        let two = super::quit_body(&["Benchmark".to_owned(), "The game".to_owned()]);
        assert!(two.starts_with("2 jobs are running."), "{two}");
        assert!(two.contains("stop them?"));
    }
}
