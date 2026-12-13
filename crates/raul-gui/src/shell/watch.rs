// SPDX-License-Identifier: GPL-3.0-only
//! What the shell keeps current behind the pages: the Instance (`raul config get instance`) and the Profile's
//! versions (`raul versions list`), each read again after a job that changed them.

use super::App;
use super::helpers::without_command;
use crate::changes::Unsaved;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::{Flow, View};
use std::collections::HashSet;

crate::texts!(TEXTS {
    INSTANCE_UNREAD = "The Instance could not be read: {why}. Trying again in a moment.";
});

/// How the shell keeps [`ShellState::instance`] current: one `raul config get instance` at start, and another after
/// each `raul config set` or `unset` job ends. A lookup that fails says why once and is tried again after a wait that
/// doubles with each failure, so one bad answer does not leave every page without an Instance for the session.
#[derive(Debug, Default)]
pub(super) struct InstanceLookup {
    /// Whether the first lookup was started.
    pub(super) asked: bool,
    /// The Instance is given, as in a fixture: nothing looks it up.
    pub(super) fixed: bool,
    /// The lookup that runs.
    pub(super) job: Option<JobId>,
    /// Configuration changes already seen to end.
    pub(super) seen: HashSet<JobId>,
    /// A configuration change ended while a lookup ran: look again once it ends, or the last one failed.
    pub(super) again: bool,
    /// How many looks failed in a row; the wait before the next one grows with each.
    pub(super) failures: u32,
    /// The time the next look may start, in the frame clock of [`ShellState::now`].
    pub(super) at: f64,
}

impl InstanceLookup {
    /// Plans another look: `now` plus a wait of 2 seconds that doubles with each failure in a row, up to a minute.
    pub(super) fn retry(&mut self, now: f64) {
        self.failures = self.failures.saturating_add(1);
        let doubling = i32::try_from(self.failures).unwrap_or(5).min(5);
        self.at = now + 2.0_f64.powi(doubling);
        self.again = true;
    }
}

/// Reads the Profile's versions (`raul versions list`) when the window starts and again after every job that wrote
/// something, so the changes bar ("You have unsaved changes") shows on every page as soon as the Profile differs from
/// its current version, and a Profile with no version yet is offered one. Before, only the Versions page read it.
#[derive(Debug, Default)]
pub(super) struct VersionsWatch {
    /// The versions are given, as in a fixture: nothing reads them again behind the shell state the fixture shows.
    pub(super) fixed: bool,
    /// The read that runs.
    pub(super) job: Option<JobId>,
    /// Writing jobs already seen to end.
    pub(super) seen: HashSet<JobId>,
    /// The Instance the last read was for; a new Instance reads again.
    pub(super) instance: Option<String>,
    /// A write ended while a read ran: read again once it ends.
    pub(super) again: bool,
}

impl App {
    /// Keeps [`ShellState::instance`] current (see [`InstanceLookup`]).
    pub(super) fn track_instance(&mut self) {
        // While setup runs the pages do not read the Instance: the wizard names its profile, and a read started now
        // would name the profile the wizard renames a moment later. The lookup starts again once setup is left.
        let in_setup = self.view == View::Flow(Flow::Setup);
        let now = self.shell.now;
        let lookup = &mut self.instance;
        if lookup.fixed {
            return;
        }
        if in_setup {
            lookup.again |= lookup.asked;
            return;
        }
        if let Some(id) = lookup.job
            && self.jobs.is_over(id)
        {
            lookup.job = None;
            let answer = self
                .jobs
                .output(id)
                .filter(|o| o.code == Some(0))
                .and_then(|o| instance_of(&o.stdout));
            if let Some(found) = answer {
                self.shell.instance = found;
                lookup.failures = 0;
                lookup.at = 0.0;
            } else {
                // A lookup that did not answer says why once, then looks again after a growing wait: without one,
                // a single bad `raul config get` left every page without an Instance for the whole session. A command
                // that ended well but named nothing readable gave no reason to say, so it only looks again.
                let failed = self.jobs.output(id).is_none_or(|o| o.code != Some(0));
                if failed && lookup.failures == 0 {
                    let why = self.jobs.output(id).map_or_else(
                        || {
                            self.jobs
                                .failure(id)
                                .map_or_else(String::new, |f| f.what.clone())
                        },
                        crate::pages::settings::failure_of,
                    );
                    self.shell
                        .toast(INSTANCE_UNREAD.replace("{why}", without_command(&why)));
                }
                lookup.retry(now);
            }
        }
        let changed = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| {
                j.op == raul_ui_service::registry::Action::Config.command()
                    && j.writes
                    && matches!(j.state, JobState::Finished(_))
            })
            .filter(|j| lookup.seen.insert(j.id))
            .count()
            > 0;
        if changed {
            lookup.again = true;
        }
        let first = !lookup.asked;
        if lookup.job.is_none() && (first || (lookup.again && now >= lookup.at)) {
            let Some(cmd) = raul_ui_service::registry::command("config-get") else {
                lookup.retry(now);
                return;
            };
            match self
                .jobs
                .start(cmd.action, cmd.args(["instance".to_owned()]), cmd.writes)
            {
                Ok(id) => {
                    lookup.asked = true;
                    lookup.again = false;
                    lookup.job = Some(id);
                }
                // Nothing could be started: look again later rather than spend every frame on it.
                Err(_) => lookup.retry(now),
            }
        }
    }

    /// Keeps the changes bar true: see [`VersionsWatch`]. An open changes dialog is never replaced under the person,
    /// and a fixture's shell state is left as it was given.
    pub(super) fn track_versions(&mut self) {
        if self.versions.fixed {
            return;
        }
        if self.view == View::Flow(Flow::Setup) {
            return;
        }
        let Some(instance) = self.shell.instance.clone() else {
            return;
        };
        let watch = &mut self.versions;
        if let Some(id) = watch.job
            && self.jobs.is_over(id)
        {
            watch.job = None;
            let listed = self
                .jobs
                .output(id)
                .filter(|o| o.code == Some(0))
                .and_then(|o| raul_ui_model::pages::profile_versions::parse_list(&o.stdout).ok());
            if let Some(listed) = listed
                && !self
                    .shell
                    .unsaved
                    .as_ref()
                    .is_some_and(crate::changes::Unsaved::dialog_open)
            {
                self.shell.unsaved = Unsaved::keep_dismissal(
                    crate::pages::profile_versions::bar_of(&listed),
                    self.shell.unsaved.as_ref(),
                );
            }
        }
        let wrote = self
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| j.writes && matches!(j.state, JobState::Finished(_)))
            .filter(|j| watch.seen.insert(j.id))
            .count()
            > 0;
        if wrote || watch.instance.as_deref() != Some(instance.as_str()) {
            watch.again = true;
        }
        if watch.job.is_none() && watch.again {
            watch.again = false;
            watch.instance = Some(instance.clone());
            watch.job = crate::pages::settings::start_job(
                &mut self.jobs,
                &self.shell.active_profile,
                &raul_ui_model::pages::profile_versions::list_command(&instance),
                None,
            )
            .ok();
        }
    }
}

/// The Instance a `raul config get instance --json` document names: `Some(None)` when it is not set, `None` when
/// the output is not such a document, carries an error or has no `instance` entry (the shell then keeps what it
/// had).
pub fn instance_of(stdout: &str) -> Option<Option<String>> {
    let doc: serde_json::Value = serde_json::from_str(stdout).ok()?;
    if doc.get("contract").and_then(serde_json::Value::as_str) != Some("raul-config")
        || doc
            .get("schema_version")
            .and_then(serde_json::Value::as_u64)
            != Some(1)
        || !doc.get("error").is_none_or(serde_json::Value::is_null)
    {
        return None;
    }
    let entry = doc
        .get("entries")?
        .as_array()?
        .iter()
        .find(|e| e.get("key").and_then(serde_json::Value::as_str) == Some("instance"))?;
    match entry.get("value")? {
        serde_json::Value::Null => Some(None),
        serde_json::Value::String(path) => Some(Some(path.clone())),
        _ => None,
    }
}
