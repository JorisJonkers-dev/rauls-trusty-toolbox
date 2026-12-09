// SPDX-License-Identifier: GPL-3.0-only
//! The Mods of a collection whose installer asks questions, installed one after another through the install dialog
//! of the Mods page: its install options at once (the archive is the one in the downloads folder), the Mod named as
//! the collection names it, and "N mods need installer choices · 1 of N" above. The choices made are kept with the
//! Mod (`.nvmod/fomod-answers.json`, which the install writes), so they can become the collection's recommended ones.
//!
//! A Mod the collection recommends install options for opens on the prompt of ADR-0034 (its message, the options with
//! their reasons, "Use recommended" or "Choose myself"), and is installed through `raul modlist install --only`, which
//! records whether the choices were the recommended ones. The queue also keeps what the collection recommends for each
//! Mod and which Mods were installed with other choices, for the "Custom choices" mark of the rows.

use super::PageCx;
use super::mods_install::Panel;
use crate::theme::Tokens;
use eframe::egui;
use raul_ui_model::mod_groups::Groups;
use raul_ui_model::pages::collection_fomod::{Recommended, parse_choices, parse_custom};
use raul_ui_model::pages::mods_install::Phase;
use std::collections::BTreeMap;
use std::path::Path;

crate::texts!(QUEUE_TEXTS {
    CHOICES_ONE = "1 mod needs installer choices";
    CHOICES_N = "{n} mods need installer choices · {i} of {n}";
    INSTALL_ASKS = "Install";
    INSTALL_NAMED = "Install {name}";
    CHOOSE = "Choose…";
    NO_ARCHIVE = "The archive of {name} is not in the downloads folder any more.";
    CUSTOM = "Custom choices";
    USE_ALL = "Use recommended for all";
    USE_ALL_SUB = "Every mod gets the options the collection recommends. One that no longer matches waits for you.";
    ASK_EACH = "Ask me for each";
    ASK_EACH_SUB = "Each mod waits for you, with the recommended options ticked.";
    CONFIRM_OPTIONS = "{n} of these mods have install options the collection recommends.";
    QUEUE_DONE = "{n} installed, {m} failed";
});

/// One Mod waiting for its installer choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    /// Its id in the collection.
    pub id: String,
    /// Its folder name, which the install gives it.
    pub name: String,
    /// The archive's path.
    pub archive: String,
    /// The collection it is part of.
    pub list: String,
    /// What the collection recommends for its installer, when it does.
    pub rec: Option<Recommended>,
}

/// The queue and the dialog it shows.
#[derive(Debug, Default)]
pub struct Queue {
    panel: Panel,
    waiting: Vec<Waiting>,
    total: usize,
    done: usize,
    instance: String,
    /// What each collection recommends, by list id and Mod id.
    recs: BTreeMap<String, BTreeMap<String, Recommended>>,
    /// The Mods of the open collection installed with other choices than it recommends.
    custom: Vec<String>,
    /// The Mod on show, by id.
    current: Option<String>,
    /// The Mods of this queue that went in.
    installed: usize,
    /// The Mods that failed and why, not yet taken by the page.
    failed: Vec<(String, String)>,
    /// How many of this queue failed.
    failures: usize,
}

/// The archive named `file` in the Instance's downloads folder, by name without regard to case.
#[must_use]
pub fn archive_in(instance: &str, file: &str) -> Option<String> {
    let dir = Path::new(instance).join("downloads");
    let exact = dir.join(file);
    if exact.is_file() {
        return Some(exact.to_string_lossy().into_owned());
    }
    std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(file))
        .map(|e| e.path().to_string_lossy().into_owned())
}

impl Queue {
    /// Whether the dialog shows.
    pub fn is_open(&self) -> bool {
        self.panel.is_open()
    }

    /// Whether Mods wait, the one on show included.
    pub fn is_running(&self) -> bool {
        self.is_open() || !self.waiting.is_empty()
    }

    /// Starts the queue with `mods` for `profile` of `instance`; a queue that runs is left as it is.
    pub fn start(&mut self, instance: &str, profile: Option<String>, mods: Vec<Waiting>) {
        if self.is_running() || mods.is_empty() {
            return;
        }
        instance.clone_into(&mut self.instance);
        self.total = mods.len();
        self.done = 0;
        self.installed = 0;
        self.failures = 0;
        self.waiting = mods;
        self.panel.follow_profile(profile);
        self.open_next();
    }

    fn note(&self) -> String {
        if self.total == 1 {
            CHOICES_ONE.to_owned()
        } else {
            CHOICES_N
                .replace("{n}", &self.total.to_string())
                .replace("{i}", &(self.done + 1).to_string())
        }
    }

    fn open_next(&mut self) {
        if self.waiting.is_empty() {
            return;
        }
        let next = self.waiting.remove(0);
        let note = self.note();
        self.current = Some(next.id.clone());
        self.panel.open_archive(
            &self.instance,
            &next.archive,
            &next.name,
            Some(note),
            Some(super::mods_install::ForList {
                list: next.list,
                id: next.id,
                rec: next.rec,
            }),
        );
    }

    /// Takes in what `raul modlist show --json` printed for `list`: the install options it recommends.
    pub fn take_show(&mut self, list: &str, stdout: &str) {
        self.recs.insert(list.to_owned(), parse_choices(stdout));
    }

    /// Takes in what `raul modlist plan --json` printed: the Mods installed with other choices.
    pub fn take_plan(&mut self, stdout: &str) {
        self.custom = parse_custom(stdout);
    }

    /// What `list` recommends for the installer of Mod `id`.
    pub fn recommended(&self, list: &str, id: &str) -> Option<&Recommended> {
        self.recs.get(list)?.get(id)
    }

    /// Whether Mod `id` of the open collection was installed with other choices than recommended.
    pub fn is_custom(&self, id: &str) -> bool {
        self.custom.iter().any(|c| c == id)
    }

    /// Takes in what the dialog finished; returns whether a Mod was installed, so the page reads the profile again.
    /// After an install the next Mod's options show; a dialog closed without an install ends the queue.
    /// A Mod that fails is recorded with its reason and the queue goes on with the next one.
    pub fn background(&mut self, cx: &mut PageCx<'_>) -> bool {
        let was_open = self.panel.is_open();
        let installed = self.panel.background(cx).installed.is_some();
        if installed {
            self.installed += 1;
            self.next(cx);
        } else if self.panel.state.phase == Phase::Failed {
            let why = self.panel.state.problem.clone().unwrap_or_default();
            if let Some(id) = self.current.take() {
                self.failed.push((id, why));
            }
            self.failures += 1;
            self.panel.dismiss();
            self.next(cx);
        } else if was_open && !self.panel.is_open() {
            self.waiting.clear();
            self.current = None;
        }
        installed
    }

    /// Goes on with the next Mod; after the last one, says how the queue went when something failed.
    fn next(&mut self, cx: &mut PageCx<'_>) {
        self.done += 1;
        self.current = None;
        if self.waiting.is_empty() {
            if self.failures > 0 {
                cx.shell.toast(
                    QUEUE_DONE
                        .replace("{n}", &self.installed.to_string())
                        .replace("{m}", &self.failures.to_string()),
                );
            }
        } else {
            self.open_next();
        }
    }

    /// The Mods that failed since the last call, each with why; the page shows them as failed rows.
    pub fn take_failed(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.failed)
    }

    /// Draws the dialog when it shows; a dialog closed by Cancel ends the queue.
    pub fn ui(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, t: &Tokens) {
        if !self.panel.is_open() {
            return;
        }
        let instance = self.instance.clone();
        self.panel.ui(ctx, cx, t, &instance, &Groups::default());
        if self.panel.take_skipped() {
            self.done += 1;
            self.open_next();
        } else if !self.panel.is_open() && self.panel.state.installed.is_none() {
            self.waiting.clear();
        }
    }

    /// The dialog, for a test that looks at its state.
    #[cfg(test)]
    pub fn panel(&self) -> &Panel {
        &self.panel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_archive_is_found_in_the_downloads_folder_without_regard_to_case() {
        let dir = std::env::temp_dir().join(format!("raul-queue-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("downloads")).unwrap();
        std::fs::write(dir.join("downloads/Chooser-1.zip"), b"x").unwrap();
        let inst = dir.to_string_lossy().into_owned();
        assert!(archive_in(&inst, "chooser-1.ZIP").is_some_and(|p| Path::new(&p).is_file()));
        assert!(archive_in(&inst, "Chooser-1.zip").is_some());
        assert_eq!(archive_in(&inst, "Other.zip"), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_note_counts_where_the_queue_is() {
        let mut q = Queue {
            total: 3,
            done: 1,
            ..Queue::default()
        };
        assert_eq!(q.note(), "3 mods need installer choices · 2 of 3");
        q.total = 1;
        q.done = 0;
        assert_eq!(q.note(), CHOICES_ONE);
    }
}
