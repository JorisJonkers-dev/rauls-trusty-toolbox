// SPDX-License-Identifier: GPL-3.0-only
//! The "Installer choices" view of a collection (ADR-0034), without a toolkit: the commands it starts
//! (`raul modlist choices`) and what their JSON documents say, as plain data.
//!
//! - [`parse_rows`]: each Mod whose installer asks, with its state (configured, changed by you, not configured), where its choices come from
//!   and, after a check, what does not fit its archive.
//! - [`parse_installer`]: one Mod's installer steps, groups and options on the path its choices take: what is chosen,
//!   why, what is locked, and where each group's answer comes from.
//! - [`answers_of`]: the answers a person's edit gives, in the form `--set` reads.

use serde::Deserialize;
use std::collections::BTreeMap;

use super::settings::Command;

/// Where a Mod's choices stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Configured: the collection's own choices.
    #[serde(alias = "baked")]
    Configured,
    /// Changed by you: the Profile's own choices, or installed with other answers.
    #[serde(alias = "custom")]
    ChangedByYou,
    /// Not configured: no choices, the installer asks.
    #[serde(alias = "asks")]
    NotConfigured,
}

/// What a check found wrong with a Mod's choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProblemKind {
    /// An option the choices name is not in the installer.
    MissingOption,
    /// The installer asks a group the choices do not answer.
    UncoveredStep,
    /// An installed plugin needs a master the Profile does not have.
    MissingMaster,
    /// The installer refused the choices.
    Refused,
    /// The archive could not be read.
    Unreadable,
}

/// One problem, in a sentence.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Problem {
    /// What kind.
    pub kind: ProblemKind,
    /// The question id it is about, when it is one group's.
    #[serde(default)]
    pub group: Option<String>,
    /// The sentence.
    pub detail: String,
}

/// One Mod of the view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Row {
    /// The Mod's id in the list.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Where its choices stand.
    pub state: State,
    /// Where they come from: `collection`, `profile`, `installed` or `none`.
    pub source: String,
    /// The collection author's word on the Mod.
    #[serde(default)]
    pub message: Option<String>,
    /// The archive in the downloads folder, when it is there.
    #[serde(default)]
    pub archive: Option<String>,
    /// Whether the Mod is installed.
    #[serde(default)]
    pub installed: bool,
    /// What a check found (empty before a check).
    #[serde(default)]
    pub problems: Vec<Problem>,
}

/// The view's list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Rows {
    /// The Profile.
    pub profile: String,
    /// Whether the rows were checked against their archives.
    #[serde(default)]
    pub checked: bool,
    /// The Mods.
    pub mods: Vec<Row>,
}

/// Where the chosen options of a group come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GroupSource {
    /// The Mod's choices answer it.
    #[serde(alias = "baked")]
    Configured,
    /// The installer's own default.
    Default,
    /// The choices name an option the installer lacks; the default stands in.
    Stale,
}

/// A lock on an option, with the reason.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Lock {
    /// Why.
    pub reason: String,
    /// `false` for the locked option (kept chosen), `true` for one it rules out.
    pub conflict: bool,
}

/// One option of a group.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Opt {
    /// Its name.
    pub name: String,
    /// The author's description.
    #[serde(default)]
    pub description: String,
    /// Its picture inside the archive.
    #[serde(default)]
    pub image: Option<String>,
    /// Whether it can be chosen.
    pub usable: bool,
    /// Whether it is chosen.
    pub chosen: bool,
    /// Why, as the choices say.
    #[serde(default)]
    pub why: Option<String>,
    /// Its lock.
    #[serde(default)]
    pub lock: Option<Lock>,
}

/// One group of a step.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Group {
    /// The question id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// At most one option.
    pub one: bool,
    /// Settled by the installer.
    #[serde(default)]
    pub decided: bool,
    /// Where the answer comes from.
    pub source: GroupSource,
    /// The options the choices name that the installer lacks.
    #[serde(default)]
    pub missing: Vec<String>,
    /// The options.
    pub options: Vec<Opt>,
}

/// One step.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Step {
    /// Its name.
    pub step: String,
    /// Its groups.
    pub groups: Vec<Group>,
}

/// One Mod's installer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Installer {
    /// The Mod's id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The installer's module name.
    #[serde(default)]
    pub module: Option<String>,
    /// Whether the Profile has its own choices for it (changed by you).
    #[serde(default, alias = "custom")]
    pub changed_by_you: bool,
    /// The collection author's word on the Mod.
    #[serde(default)]
    pub message: Option<String>,
    /// The steps.
    pub steps: Vec<Step>,
}

/// Reads the list document.
///
/// # Errors
/// Not the document `raul modlist choices --json` prints.
pub fn parse_rows(stdout: &str) -> Result<Rows, String> {
    serde_json::from_str(stdout.trim()).map_err(|e| format!("not a list of installer choices: {e}"))
}

/// Reads one Mod's installer.
///
/// # Errors
/// Not the document `raul modlist choices --mod <id> --json` prints.
pub fn parse_installer(stdout: &str) -> Result<Installer, String> {
    serde_json::from_str(stdout.trim()).map_err(|e| format!("not an installer: {e}"))
}

impl Installer {
    /// Ticks option `name` of group `id`: in a group of one it is the only one chosen; in another group it is
    /// switched. A locked or unusable option does not change.
    pub fn toggle(&mut self, id: &str, name: &str) {
        let Some(g) = self
            .steps
            .iter_mut()
            .flat_map(|s| &mut s.groups)
            .find(|g| g.id == id)
        else {
            return;
        };
        let Some(at) = g.options.iter().position(|o| o.name == name) else {
            return;
        };
        if !g.options[at].usable || g.options[at].lock.is_some() {
            return;
        }
        if g.one {
            if g.options
                .iter()
                .any(|o| o.chosen && o.lock.as_ref().is_some_and(|l| !l.conflict))
            {
                return;
            }
            for (i, o) in g.options.iter_mut().enumerate() {
                o.chosen = i == at;
            }
        } else {
            g.options[at].chosen = !g.options[at].chosen;
        }
    }

    /// The answers the chosen options give, by question id, as `--set` reads them. Groups the installer settled are
    /// left out: it settles them again.
    #[must_use]
    pub fn answers(&self) -> BTreeMap<String, Vec<String>> {
        self.steps
            .iter()
            .flat_map(|s| &s.groups)
            .filter(|g| !g.decided)
            .map(|g| {
                (
                    g.id.clone(),
                    g.options
                        .iter()
                        .filter(|o| o.chosen)
                        .map(|o| o.name.clone())
                        .collect(),
                )
            })
            .collect()
    }
}

/// The answers file `--set` reads, for `answers`.
#[must_use]
pub fn answers_of(answers: &BTreeMap<String, Vec<String>>) -> String {
    serde_json::json!({ "answers": answers }).to_string()
}

fn words<'a>(list: &'a str, instance: &'a str, profile: &'a str) -> Vec<&'a str> {
    vec![
        "modlist",
        "choices",
        list,
        "--instance",
        instance,
        "--profile",
        profile,
    ]
}

/// `raul modlist choices <list> ...`, with `--check` when `check`.
#[must_use]
pub fn rows_command(list: &str, instance: &str, profile: &str, check: bool) -> Command {
    let mut w = words(list, instance, profile);
    if check {
        w.push("--check");
    }
    Command::read("modlist-choices", 2, &w)
}

/// `raul modlist choices <list> --mod <id> ...`: one Mod's installer.
#[must_use]
pub fn installer_command(list: &str, instance: &str, profile: &str, id: &str) -> Command {
    let mut w = words(list, instance, profile);
    w.extend(["--mod", id]);
    Command::read("modlist-choices", 2, &w)
}

/// `raul modlist choices <list> --mod <id> --set <file>`: saves the person's answers as the Profile's choices.
#[must_use]
pub fn set_command(list: &str, instance: &str, profile: &str, id: &str, file: &str) -> Command {
    let mut w = words(list, instance, profile);
    w.extend(["--mod", id, "--set", file]);
    Command::write("modlist-choices-change", 2, &w)
}

/// `raul modlist choices <list> --mod <id> --clear`: back to the collection's choices.
#[must_use]
pub fn clear_command(list: &str, instance: &str, profile: &str, id: &str) -> Command {
    let mut w = words(list, instance, profile);
    w.extend(["--mod", id, "--clear"]);
    Command::write("modlist-choices-change", 2, &w)
}

/// `raul modlist choices <list> --mod <id> --reinstall`: installs the Mod again with its choices.
#[must_use]
pub fn reinstall_command(list: &str, instance: &str, profile: &str, id: &str) -> Command {
    let mut w = words(list, instance, profile);
    w.extend(["--mod", id, "--reinstall"]);
    Command::write("modlist-choices-change", 2, &w)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: &str = r#"{"list":"picks","profile":"Default","checked":true,"mods":[
      {"id":"chooser","name":"Chooser","state":"configured","source":"collection","message":"Set up.","archive":"Chooser.zip",
       "installed":false,"problems":[{"kind":"missing-option","group":"Look/Style","detail":"the installer no longer offers `Shiny` in `Look/Style`"}]},
      {"id":"other","name":"Other","state":"not-configured","source":"none","message":null,"archive":"Other.7z","installed":false,"problems":[]}]}"#;

    const INSTALLER: &str = r#"{"id":"chooser","name":"Chooser","module":"Chooser","changed_by_you":false,"message":"Set up.",
      "archive":"Chooser.zip","steps":[{"step":"Look","groups":[{"id":"Look/Style","name":"Style","one":true,"decided":false,
      "source":"baked","options":[
        {"name":"Plain","description":"The plain one","usable":true,"chosen":false},
        {"name":"Fancy","description":"The fancy one","usable":true,"chosen":true,"why":"Matches."}]},
      {"id":"Look/Bits","name":"Bits","one":false,"decided":false,"source":"default","options":[
        {"name":"Patch","description":"","usable":true,"chosen":false,"lock":{"option":"Patch","reason":"Needed.","conflict":false}},
        {"name":"Sound","description":"","usable":true,"chosen":false}]}]}]}"#;

    #[test]
    fn the_old_state_words_still_read() {
        let old = ROWS.replace("\"configured\"", "\"baked\"").replace("\"not-configured\"", "\"asks\"");
        let rows = parse_rows(&old).unwrap();
        assert_eq!(rows.mods[0].state, State::Configured);
        assert_eq!(rows.mods[1].state, State::NotConfigured);
        let i = parse_installer(&INSTALLER.replace("\"changed_by_you\"", "\"custom\"")).unwrap();
        assert_eq!(i.steps[0].groups[0].source, GroupSource::Configured);
        assert!(!i.changed_by_you);
    }

    #[test]
    fn the_rows_say_state_source_and_problems() {
        let rows = parse_rows(ROWS).unwrap();
        assert!(rows.checked);
        assert_eq!(rows.mods[0].state, State::Configured);
        assert_eq!(rows.mods[0].source, "collection");
        assert_eq!(rows.mods[0].problems[0].kind, ProblemKind::MissingOption);
        assert_eq!(rows.mods[1].state, State::NotConfigured);
        assert!(parse_rows("{}").is_err());
    }

    #[test]
    fn an_edit_ticks_options_by_the_group_rule_and_gives_the_answers() {
        let mut i = parse_installer(INSTALLER).unwrap();
        assert_eq!(i.steps[0].groups[0].source, GroupSource::Configured);
        assert_eq!(
            i.steps[0].groups[0].options[1].why.as_deref(),
            Some("Matches.")
        );
        i.toggle("Look/Style", "Plain");
        i.toggle("Look/Bits", "Sound");
        i.toggle("Look/Bits", "Patch"); // locked: no change
        let a = i.answers();
        assert_eq!(a["Look/Style"], ["Plain"]);
        assert_eq!(a["Look/Bits"], ["Sound"]);
        assert!(answers_of(&a).contains("\"answers\""));
    }

    #[test]
    fn the_commands_name_the_list_the_profile_and_the_mod() {
        let c = set_command("beautiful", "/i", "Beautiful", "psro", "/t/a.json");
        assert!(c.writes);
        assert_eq!(
            c.words,
            [
                "modlist",
                "choices",
                "beautiful",
                "--instance",
                "/i",
                "--profile",
                "Beautiful",
                "--mod",
                "psro",
                "--set",
                "/t/a.json"
            ]
        );
        assert!(
            rows_command("b", "/i", "P", true)
                .words
                .contains(&"--check".to_owned())
        );
        assert!(!installer_command("b", "/i", "P", "x").writes);
        assert!(
            reinstall_command("b", "/i", "P", "x")
                .words
                .contains(&"--reinstall".to_owned())
        );
        assert!(
            clear_command("b", "/i", "P", "x")
                .words
                .contains(&"--clear".to_owned())
        );
    }
}
