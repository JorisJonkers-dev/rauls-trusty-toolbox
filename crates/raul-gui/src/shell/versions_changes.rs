// SPDX-License-Identifier: GPL-3.0-only
//! The changes the unsaved-changes dialog asks for (discard, save, a new version): the `raul versions` commands that
//! carry them out, and what the person is told when one is refused or fails.

use super::App;
use super::helpers::without_command;
use crate::changes::{Request, Unsaved};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::profile_versions::{discard_command, save_command, update_command};

crate::texts!(TEXTS {
    CHANGES_NO_INSTANCE = "No Instance is set up yet, so the change was not made.";
    CHANGES_FAILED = "The change did not go through: {why}";
});

/// A change the dialog asked for whose command runs.
#[derive(Debug)]
pub(super) struct PendingChange {
    pub(super) job: JobId,
    pub(super) request: Request,
    /// The dialog as the change was asked from it, which comes back when the command fails.
    pub(super) from: Unsaved,
    /// The Profile that was active then: the dialog comes back for no other.
    pub(super) profile: String,
}

/// Opens the dialog where `request` was asked from, with what the person typed.
pub(super) fn reopen(unsaved: &mut Unsaved, request: &Request) {
    match request {
        Request::Create(name) => unsaved.open_name(name),
        Request::Discard | Request::SaveCurrent => unsaved.open_list(),
    }
}

/// [`reopen`] for several requests at once: one with a typed name wins, so the name is not lost.
pub(super) fn reopen_for(unsaved: &mut Unsaved, requests: &[&Request]) {
    let typed = requests.iter().find(|r| matches!(r, Request::Create(_)));
    if let Some(request) = typed.or_else(|| requests.first()) {
        reopen(unsaved, request);
    }
}

impl App {
    /// Starts the `raul versions` commands the changes dialog asked for. The Instance is checked before the dialog's
    /// requests are taken: with none there is nothing to run them against, so that is said and the dialog stays. Every
    /// command that starts is kept in [`App::changes`], also when another is refused. Every command that could not
    /// start is said and the dialog reopens for another try, with a typed name kept; one that ran and failed does so
    /// from its job (see [`App::track_changes`]).
    pub(super) fn run_changes_requests(&mut self) {
        let asked = self
            .shell
            .unsaved
            .as_ref()
            .is_some_and(Unsaved::has_requests);
        if !asked {
            return;
        }
        let Some(instance) = self.shell.instance.clone() else {
            if let Some(unsaved) = self.shell.unsaved.as_mut() {
                // Nothing waits for a change that cannot run: the dialog comes back where it was asked from.
                let requests = unsaved.take_requests();
                reopen_for(unsaved, &requests.iter().collect::<Vec<_>>());
            }
            self.shell.toast(CHANGES_NO_INSTANCE);
            return;
        };
        let Some(unsaved) = self.shell.unsaved.as_mut() else {
            return;
        };
        let requests = unsaved.take_requests();
        let from = unsaved.clone();
        let before = self.changes.len();
        let mut refused = Vec::new();
        for request in requests {
            let command = match &request {
                Request::Discard => discard_command(&instance),
                Request::SaveCurrent => update_command(&instance),
                Request::Create(name) => save_command(&instance, name),
            };
            match crate::pages::settings::start_job(
                &mut self.jobs,
                &self.shell.active_profile,
                &command,
                None,
            ) {
                Ok(job) => self.changes.push(PendingChange {
                    job,
                    request,
                    from: from.clone(),
                    profile: self.shell.active_profile.clone(),
                }),
                Err(said) => refused.push((request, said)),
            }
        }
        if self.changes.len() > before {
            self.shell.versions_due = true;
        }
        if refused.is_empty() {
            self.shell.unsaved = None;
        } else {
            // The dialog comes back, so the person can try again once the other change has ended.
            let again: Vec<&Request> = refused.iter().map(|(request, _)| request).collect();
            reopen_for(unsaved, &again);
            for (_, said) in &refused {
                self.shell.toast(said.what.to_owned());
            }
        }
    }

    /// Says why a change the changes dialog asked for did not go through, which only its job knows, and brings the
    /// dialog back with what the person typed. A dialog that is open already is left as it is, and so is the one of
    /// another Profile.
    pub(super) fn track_changes(&mut self) {
        let mut failed = Vec::new();
        for change in std::mem::take(&mut self.changes) {
            let why = if let Some(out) = self.jobs.output(change.job) {
                if out.code == Some(0) {
                    continue;
                }
                crate::pages::settings::failure_of(out)
            } else if let Some(why) = self.jobs.failure(change.job) {
                why.what.clone()
            } else {
                self.changes.push(change);
                continue;
            };
            failed.push((change, why));
        }
        for (change, why) in failed {
            self.shell
                .toast(CHANGES_FAILED.replace("{why}", without_command(&why)));
            let open = self
                .shell
                .unsaved
                .as_ref()
                .is_some_and(Unsaved::dialog_open);
            if !open && change.profile == self.shell.active_profile {
                // What was read since the change was asked is newer than what it was asked from, so it is kept.
                let unsaved = self.shell.unsaved.get_or_insert(change.from);
                reopen(unsaved, &change.request);
            }
        }
    }
}
