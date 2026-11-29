// SPDX-License-Identifier: GPL-3.0-only
//! The toolkit-free state of installing a Mod from an archive, the dialog of the Mods page: the archive chosen from
//! the ones found, the plan that asks the FOMOD's questions when there are any (page by page), the review of what the
//! install will do, the install itself and how it ended.
//!
//! The first step is a plan (`raul install <archive> --dry-run`): nothing is written. An archive with no questions
//! goes to the review. One with questions shows them a page at a time, and when the last page is answered a second
//! plan with the answers (a file that maps each question to the options chosen) tells what the install would add. The
//! install runs from the review. A stop or a refusal leaves the mod list as it was.

use super::settings::Command;
use crate::wizard::{AnswerError, FomodQuestion, FomodWizard, GroupRule, OptionKind};
use std::collections::BTreeMap;

/// `raul install <archive> --instance <dir> [--answers <file>] [--after <separator>] [--dry-run]`: with `--after`
/// the Mod is listed right below that separator, which is the first place of the group under it, in the one change
/// that installs it.
pub fn install_command(
    instance: &str,
    archive: &str,
    answers: Option<&str>,
    spot: &crate::mod_groups::Install,
    dry_run: bool,
) -> Command {
    let mut words = vec!["install", archive, "--instance", instance];
    if let Some(file) = answers {
        words.extend(["--answers", file]);
    }
    if let crate::mod_groups::Install::After(separator) = spot {
        words.extend(["--after", separator]);
    }
    if dry_run {
        words.push("--dry-run");
    }
    Command::write("install", 1, &words)
}

/// The archive extensions the downloads list offers.
pub const ARCHIVE_EXTENSIONS: [&str; 4] = ["zip", "7z", "rar", "fomod"];

/// Whether a file name looks like a Mod archive.
pub fn is_archive(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ARCHIVE_EXTENSIONS
            .iter()
            .any(|e| ext.eq_ignore_ascii_case(e))
    })
}

/// Where the install is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// Nothing is open.
    #[default]
    Closed,
    /// The archive is being chosen.
    Choosing,
    /// A plan runs: the archive is being read.
    Planning,
    /// The archive asks questions, a page at a time.
    Asking,
    /// What the install will do is shown; Install starts it.
    Reviewing,
    /// The install runs.
    Installing,
    /// A stop was asked; the job ends at its next safe point.
    Stopping,
    /// The install did not happen.
    Failed,
}

/// One archive of the list the dialog offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    /// Its full path.
    pub path: String,
    /// Its file name.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Whether it has install options (a FOMOD): `None` when the archive could not be looked into.
    pub options: Option<bool>,
    /// Whether a Mod in the Instance came from it.
    pub installed: bool,
}

/// What the install will add, as the plan reports it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// The Mod's folder name.
    pub name: String,
    /// The version the archive's name carries, when it does.
    pub version: Option<String>,
    /// The plugins it will turn on.
    pub plugins: Vec<String>,
    /// How many files the Mod will hold.
    pub files: usize,
}

/// What an installed Mod is, for the line that says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The Mod's folder name.
    pub name: String,
    /// How many files it has.
    pub files: usize,
    /// The plugins it activated.
    pub plugins: Vec<String>,
}

/// Why the install did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The archive cannot be read: damaged, cut short or not an archive.
    Damaged,
    /// The person stopped it.
    Stopped,
    /// Refused or failed for another reason, which the problem line gives.
    Other,
}

/// The state of the install.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    /// Where it is.
    pub phase: Phase,
    /// The archive path as typed or picked.
    pub archive: String,
    /// The archives found.
    pub found: Vec<Archive>,
    /// The FOMOD questions and the answers so far.
    pub questions: Option<FomodWizard>,
    /// What is ticked now: question id to the option names.
    pub chosen: BTreeMap<String, Vec<String>>,
    /// The page of options on show, from 0.
    pub page: usize,
    /// Why the choices of the page were refused, in plain words.
    pub refused: Option<String>,
    /// What the review shows.
    pub plan: Option<Plan>,
    /// The group the Mod goes into, or `None` for the ungrouped Mods.
    pub group: Option<String>,
    /// The Mod that was installed.
    pub installed: Option<Installed>,
    /// Why it failed: the command's last words.
    pub problem: Option<String>,
    /// How it failed.
    pub failure: Option<Failure>,
}

impl State {
    /// The chooser opens with the archives found.
    pub fn open(&mut self, found: Vec<Archive>) {
        *self = State {
            phase: Phase::Choosing,
            archive: std::mem::take(&mut self.archive),
            found,
            ..State::default()
        };
    }

    /// The install is put away.
    pub fn close(&mut self) {
        *self = State::default();
    }

    /// Picks `path` as the archive.
    pub fn pick(&mut self, path: &str) {
        path.clone_into(&mut self.archive);
    }

    /// The archive chosen, without the spaces around it.
    pub fn archive_path(&self) -> &str {
        self.archive.trim()
    }

    /// The entry of the archive chosen, when it is one of the found.
    pub fn archive_entry(&self) -> Option<&Archive> {
        self.found.iter().find(|a| a.path == self.archive_path())
    }

    /// Whether Next may start: an archive is named, nothing runs, and it is not one an Installed tag marks.
    pub fn can_start(&self) -> bool {
        matches!(self.phase, Phase::Choosing | Phase::Failed)
            && !self.archive_path().is_empty()
            && !self.archive_entry().is_some_and(|a| a.installed)
    }

    /// The plan starts.
    pub fn planning(&mut self) {
        self.phase = Phase::Planning;
        self.installed = None;
        self.problem = None;
        self.failure = None;
    }

    /// The plan found questions to ask: the first page shows, with the options that must be installed ticked.
    pub fn asking(&mut self, questions: Vec<FomodQuestion>) {
        self.phase = Phase::Asking;
        self.page = 0;
        self.refused = None;
        let wizard = FomodWizard::new(questions);
        self.chosen = wizard
            .questions()
            .iter()
            .map(|q| (q.id.clone(), wizard.selection(&q.id)))
            .collect();
        self.questions = Some(wizard);
    }

    /// The question indexes of each page: a page is one install step of the FOMOD, with its groups in order.
    pub fn pages(&self) -> Vec<Vec<usize>> {
        let Some(w) = &self.questions else {
            return Vec::new();
        };
        let mut pages: Vec<(String, Vec<usize>)> = Vec::new();
        for (i, q) in w.questions().iter().enumerate() {
            match pages.last_mut() {
                Some((step, list)) if *step == q.step => list.push(i),
                _ => pages.push((q.step.clone(), vec![i])),
            }
        }
        pages.into_iter().map(|(_, list)| list).collect()
    }

    /// The questions of the page on show.
    pub fn page_questions(&self) -> Vec<&FomodQuestion> {
        let Some(w) = &self.questions else {
            return Vec::new();
        };
        self.pages().get(self.page).map_or_else(Vec::new, |list| {
            list.iter().filter_map(|i| w.questions().get(*i)).collect()
        })
    }

    /// Ticks or clears `option` of the question `id`. A choice of one replaces the one before it; an option that
    /// cannot be installed, or has to stay on, does not change.
    pub fn choose(&mut self, id: &str, option: &str, on: bool) {
        let Some(q) = self
            .questions
            .as_ref()
            .and_then(|w| w.questions().iter().find(|q| q.id == id))
        else {
            return;
        };
        let Some(o) = q.options.iter().find(|o| o.name == option) else {
            return;
        };
        if o.kind == Some(OptionKind::NotUsable) || q.rule == GroupRule::SelectAll {
            return;
        }
        if o.kind == Some(OptionKind::Required) && !on {
            return;
        }
        let one = matches!(
            q.rule,
            GroupRule::SelectExactlyOne | GroupRule::SelectAtMostOne
        );
        let picked = self.chosen.entry(id.to_owned()).or_default();
        if on {
            if one {
                picked.clear();
            }
            if !picked.iter().any(|n| n == option) {
                picked.push(option.to_owned());
            }
        } else {
            picked.retain(|n| n != option);
        }
        self.refused = None;
    }

    /// Whether `option` of the question `id` is ticked.
    pub fn is_chosen(&self, id: &str, option: &str) -> bool {
        self.chosen
            .get(id)
            .is_some_and(|c| c.iter().any(|n| n == option))
    }

    /// Checks the choices of the page on show against each group's rule. Returns the first group that breaks its
    /// rule, with why, and records nothing else; with no fault the answers of the page are recorded.
    ///
    /// # Errors
    /// The group's name and the [`AnswerError`] of the first group that breaks its rule.
    pub fn check_page(&mut self) -> Result<(), (String, AnswerError)> {
        let ids: Vec<(String, String)> = self
            .page_questions()
            .iter()
            .map(|q| (q.id.clone(), q.group.clone()))
            .collect();
        let Some(w) = self.questions.as_mut() else {
            return Ok(());
        };
        for (id, group) in ids {
            let picked = self.chosen.get(&id).cloned().unwrap_or_default();
            let names: Vec<&str> = picked.iter().map(String::as_str).collect();
            w.answer(&id, &names).map_err(|e| (group, e))?;
        }
        Ok(())
    }

    /// Goes to the next page when the page on show holds; on the last page it holds and nothing moves, and the caller
    /// plans the install. Returns whether this was the last page.
    ///
    /// # Errors
    /// The group's name and why, when a group of the page breaks its rule.
    pub fn next_page(&mut self) -> Result<bool, (String, AnswerError)> {
        self.check_page()?;
        self.refused = None;
        if self.page + 1 < self.pages().len() {
            self.page += 1;
            Ok(false)
        } else {
            Ok(true)
        }
    }

    /// Back one page; on the first page the chooser is shown again. Returns whether the chooser is shown.
    pub fn back_page(&mut self) -> bool {
        self.refused = None;
        if self.page > 0 {
            self.page -= 1;
            false
        } else {
            self.phase = Phase::Choosing;
            self.questions = None;
            self.chosen.clear();
            true
        }
    }

    /// The plan, with or without answers, says what the install does.
    pub fn reviewing(&mut self, plan: Plan) {
        self.phase = Phase::Reviewing;
        self.plan = Some(plan);
    }

    /// Back from the review: to the last page of questions, or to the chooser when there were none.
    pub fn back_from_review(&mut self) {
        self.plan = None;
        self.refused = None;
        if self.questions.is_some() {
            self.phase = Phase::Asking;
            self.page = self.pages().len().saturating_sub(1);
        } else {
            self.phase = Phase::Choosing;
        }
    }

    /// The install starts.
    pub fn installing(&mut self) {
        self.phase = Phase::Installing;
        self.problem = None;
        self.failure = None;
    }

    /// Stop was asked.
    pub fn stopping(&mut self) {
        if matches!(self.phase, Phase::Planning | Phase::Installing) {
            self.phase = Phase::Stopping;
        }
    }

    /// The Mod is installed: the dialog goes away, and what was installed stays for the line that says so.
    pub fn done(&mut self, installed: Installed) {
        *self = State {
            installed: Some(installed),
            ..State::default()
        };
    }

    /// The install did not happen; the mod list is as it was.
    pub fn failed(&mut self, why: String, failure: Failure) {
        self.phase = Phase::Failed;
        self.questions = None;
        self.chosen.clear();
        self.plan = None;
        self.problem = Some(why);
        self.failure = Some(failure);
    }

    /// Whether a command of the install runs.
    pub fn busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Planning | Phase::Installing | Phase::Stopping
        )
    }

    /// The answers file's text, when there are questions.
    pub fn answers_text(&self) -> Option<String> {
        self.questions
            .as_ref()
            .map(|q| q.answers_json().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wizard::FomodOption;

    fn option(name: &str, kind: Option<OptionKind>) -> FomodOption {
        FomodOption {
            name: name.into(),
            description: String::new(),
            kind,
        }
    }

    fn question(step: &str, group: &str, rule: GroupRule, min: usize, max: usize) -> FomodQuestion {
        FomodQuestion {
            id: format!("{step}/{group}"),
            step: step.into(),
            group: group.into(),
            rule,
            min,
            max,
            options: vec![
                option("Plain", None),
                option("Fancy", Some(OptionKind::Recommended)),
            ],
        }
    }

    fn two_pages() -> State {
        let mut s = State::default();
        s.open(vec![]);
        s.asking(vec![
            question("Main", "Look", GroupRule::SelectExactlyOne, 1, 1),
            question("Main", "Extras", GroupRule::SelectAny, 0, 2),
            question("Patches", "Patch", GroupRule::SelectAtMostOne, 0, 1),
        ]);
        s
    }

    fn archive(name: &str, installed: bool) -> Archive {
        Archive {
            path: format!("/d/{name}"),
            name: name.into(),
            size: 5,
            options: None,
            installed,
        }
    }

    #[test]
    fn the_command_names_the_archive_first_and_the_flags_after() {
        let c = install_command(
            "/i",
            "/d/a b.zip",
            Some("/t/answers.json"),
            &crate::mod_groups::Install::Top,
            true,
        );
        assert_eq!(
            c.words,
            [
                "install",
                "/d/a b.zip",
                "--instance",
                "/i",
                "--answers",
                "/t/answers.json",
                "--dry-run"
            ]
        );
        assert_eq!(c.rest()[0], "/d/a b.zip");
        assert!(c.writes);
        let plain = install_command(
            "/i",
            "/d/a.zip",
            None,
            &crate::mod_groups::Install::Top,
            false,
        );
        assert_eq!(plain.words, ["install", "/d/a.zip", "--instance", "/i"]);
        let placed = install_command(
            "/i",
            "/d/a.zip",
            None,
            &crate::mod_groups::Install::After("Fixes_separator".to_owned()),
            false,
        );
        assert_eq!(
            placed.words,
            [
                "install",
                "/d/a.zip",
                "--instance",
                "/i",
                "--after",
                "Fixes_separator"
            ],
            "installed in one change, first in the group under that separator"
        );
    }

    #[test]
    fn archives_are_told_by_their_extension() {
        assert!(is_archive("Mod.ZIP"));
        assert!(is_archive("a.7z"));
        assert!(!is_archive("notes.txt"));
        assert!(!is_archive("zip"));
    }

    #[test]
    fn an_archive_that_is_installed_cannot_be_started_and_an_unlisted_path_can() {
        let mut s = State::default();
        assert!(!s.can_start());
        s.open(vec![archive("a.zip", true), archive("b.zip", false)]);
        s.pick("/d/a.zip");
        assert!(!s.can_start());
        s.pick(" /d/b.zip ");
        assert!(s.can_start());
        assert_eq!(s.archive_entry().unwrap().name, "b.zip");
        s.pick("/elsewhere/typed.zip");
        assert!(s.can_start());
        assert!(s.archive_entry().is_none());
        s.pick("  ");
        assert!(!s.can_start());
    }

    #[test]
    fn opening_again_keeps_the_archive_and_clears_the_rest() {
        let mut s = State::default();
        s.open(vec![]);
        s.pick("/d/a.zip");
        s.failed("no".into(), Failure::Other);
        s.open(vec![archive("b.zip", false)]);
        assert_eq!(s.archive, "/d/a.zip");
        assert!(s.problem.is_none() && s.failure.is_none());
        assert_eq!(s.found.len(), 1);
    }

    #[test]
    fn the_steps_of_the_fomod_make_the_pages() {
        let s = two_pages();
        assert_eq!(s.pages(), [vec![0, 1], vec![2]]);
        assert_eq!(s.page_questions().len(), 2);
        assert_eq!(State::default().pages(), Vec::<Vec<usize>>::new());
        assert!(State::default().page_questions().is_empty());
    }

    #[test]
    fn a_choice_of_one_replaces_the_one_before_and_a_choice_of_any_adds() {
        let mut s = two_pages();
        s.choose("Main/Look", "Plain", true);
        s.choose("Main/Look", "Fancy", true);
        assert!(!s.is_chosen("Main/Look", "Plain"));
        assert!(s.is_chosen("Main/Look", "Fancy"));
        s.choose("Main/Extras", "Plain", true);
        s.choose("Main/Extras", "Fancy", true);
        assert!(s.is_chosen("Main/Extras", "Plain") && s.is_chosen("Main/Extras", "Fancy"));
        s.choose("Main/Extras", "Plain", false);
        assert!(!s.is_chosen("Main/Extras", "Plain"));
        s.choose("Main/Extras", "Fancy", true);
        assert_eq!(s.chosen["Main/Extras"], ["Fancy"]);
        s.choose("nothing", "Plain", true);
        s.choose("Main/Look", "Nope", true);
        assert!(!s.is_chosen("nothing", "Plain"));
    }

    #[test]
    fn an_option_that_has_to_stay_on_or_cannot_be_used_does_not_change() {
        let mut s = State::default();
        s.open(vec![]);
        let mut q = question("Main", "Core", GroupRule::SelectAny, 0, 3);
        q.options = vec![
            option("Base", Some(OptionKind::Required)),
            option("Broken", Some(OptionKind::NotUsable)),
            option("Extra", None),
        ];
        let mut all = question("Main", "All", GroupRule::SelectAll, 0, 3);
        all.options = vec![option("One", None), option("Two", None)];
        s.asking(vec![q, all]);
        assert!(s.is_chosen("Main/Core", "Base"));
        assert!(s.is_chosen("Main/All", "One") && s.is_chosen("Main/All", "Two"));
        s.choose("Main/Core", "Base", false);
        s.choose("Main/Core", "Broken", true);
        s.choose("Main/All", "One", false);
        assert!(s.is_chosen("Main/Core", "Base"));
        assert!(!s.is_chosen("Main/Core", "Broken"));
        assert!(s.is_chosen("Main/All", "One"));
    }

    #[test]
    fn a_page_that_breaks_its_rule_does_not_move_on() {
        let mut s = two_pages();
        let (group, why) = s.next_page().unwrap_err();
        assert_eq!(group, "Look");
        assert_eq!(why, AnswerError::TooFew { min: 1 });
        assert_eq!(s.page, 0);
        s.choose("Main/Look", "Plain", true);
        assert_eq!(s.next_page(), Ok(false));
        assert_eq!(s.page, 1);
        assert_eq!(s.next_page(), Ok(true));
        assert_eq!(s.page, 1);
        assert!(s.answers_text().unwrap().contains("Plain"));
    }

    #[test]
    fn back_goes_a_page_and_then_to_the_chooser() {
        let mut s = two_pages();
        s.choose("Main/Look", "Plain", true);
        s.next_page().unwrap();
        assert!(!s.back_page());
        assert_eq!(s.page, 0);
        assert!(s.back_page());
        assert_eq!(s.phase, Phase::Choosing);
        assert!(s.questions.is_none() && s.chosen.is_empty());
    }

    #[test]
    fn the_review_goes_back_to_the_last_page_or_the_chooser() {
        let mut s = two_pages();
        s.reviewing(Plan::default());
        assert_eq!(s.phase, Phase::Reviewing);
        s.back_from_review();
        assert_eq!((s.phase, s.page), (Phase::Asking, 1));
        let mut plain = State::default();
        plain.open(vec![]);
        plain.reviewing(Plan::default());
        plain.back_from_review();
        assert_eq!(plain.phase, Phase::Choosing);
        assert!(plain.plan.is_none());
    }

    #[test]
    fn the_steps_follow_each_other_and_a_stop_or_failure_keeps_the_archive() {
        let mut s = State::default();
        s.open(vec![]);
        s.pick("/d/a.zip");
        s.planning();
        assert!(s.busy() && !s.can_start());
        s.stopping();
        assert_eq!(s.phase, Phase::Stopping);
        assert!(s.busy());
        s.failed("stopped".into(), Failure::Stopped);
        assert!(s.can_start() && !s.busy());
        assert_eq!(s.archive_path(), "/d/a.zip");
        assert_eq!(s.failure, Some(Failure::Stopped));
        s.installing();
        assert!(s.failure.is_none());
        s.stopping();
        s.done(Installed {
            name: "A".into(),
            files: 1,
            plugins: vec![],
        });
        assert_eq!(s.phase, Phase::Closed);
        assert_eq!(s.installed.as_ref().unwrap().name, "A");
        s.stopping();
        assert_eq!(s.phase, Phase::Closed);
    }
}
