// SPDX-License-Identifier: GPL-3.0-only
//! The import of a Mod Organizer 2 profile in the setup wizard's profile step, toolkit-free: the command
//! (`raul import-mo2`, which only reads MO2 and builds a new Instance), the places it uses, and how its end is read.
//! The command ends in one of four ways: imported (exit 0, the report), the profile files disagree (exit 1, the
//! findings, nothing written), refused (exit 2, nothing written) or a step failed (exit 4, the new Instance was
//! removed again). A stop ends it without a code and keeps nothing.

use super::settings::Command;
use serde::Deserialize;

/// What the folder next to the Instance is called while the import is made: the import needs a folder that does not
/// exist yet, and the wizard swaps it for its Instance only when the person uses the profile.
pub const STAGING_SUFFIX: &str = ".mo2-import";

/// What the wizard's own Instance is renamed to when an imported one takes its place; nothing is deleted.
pub const BEFORE_SUFFIX: &str = ".before-mo2";

/// The folder the import is made in: next to the Instance.
#[must_use]
pub fn staging_of(instance: &str) -> String {
    format!("{}{STAGING_SUFFIX}", instance.trim_end_matches(['/', '\\']))
}

/// `raul import-mo2 --mo2 <dir> --instance <dir> --base <dir> [--profile <name>] [--copy]`: builds a new Instance
/// from one profile of the MO2 instance, which is only read. `copy` copies every file instead of hard-linking.
#[must_use]
pub fn import_command(
    mo2: &str,
    instance: &str,
    base: &str,
    profile: Option<&str>,
    copy: bool,
) -> Command {
    let mut words = vec![
        "import-mo2",
        "--mo2",
        mo2,
        "--instance",
        instance,
        "--base",
        base,
    ];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    if copy {
        words.push("--copy");
    }
    Command::write("import-mo2", 1, &words)
}

/// One thing the import left out or could not map, or one place the profile files disagree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Finding {
    /// The stable code (`import.mod-folder-missing`).
    pub code: String,
    /// `info`, `warning` or `error`.
    pub severity: String,
    /// What it is about: a file, a Mod or a plugin.
    pub subject: String,
    /// What was found.
    pub message: String,
}

impl Finding {
    /// The severity as the dialog says it: `Info`, `Warning` or `Error`.
    #[must_use]
    pub fn severity_word(&self) -> &'static str {
        match self.severity.as_str() {
            "error" => "Error",
            "warning" => "Warning",
            _ => "Info",
        }
    }
}

/// What a finished import made.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Report {
    /// The new Instance's folder.
    pub instance: String,
    /// The profile imported.
    pub profile: String,
    /// Enabled Mods, highest priority first.
    pub enabled_mods: Vec<String>,
    /// Active plugins in order.
    pub plugins: Vec<String>,
    /// All plugins in load order.
    pub load_order: Vec<String>,
    /// Mod folders mirrored.
    pub mods: usize,
    /// Files hard-linked.
    pub linked: usize,
    /// Files copied.
    pub copied: usize,
    /// What was left out or could not be mapped.
    pub unmapped: Vec<Finding>,
}

/// How an import ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// The profile was imported.
    Imported(Report),
    /// The profile files contradict each other; nothing was written.
    Disagree(Vec<Finding>),
    /// Refused before anything was written (not an MO2 instance, no profile, the Instance inside MO2 ...).
    Refused(String),
    /// A step failed; the new Instance was removed again.
    Failed(String),
    /// It was stopped; nothing was kept.
    Cancelled,
}

#[derive(Deserialize)]
struct Disagreements {
    disagreements: Vec<Finding>,
}

/// The last line of what the command said on standard error, without the `nvmod import-mo2:` it starts with and
/// without `refused:`.
fn why(stderr: &str) -> String {
    let line = stderr
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("");
    let line = line.strip_prefix("nvmod import-mo2: ").unwrap_or(line);
    line.strip_prefix("refused: ")
        .unwrap_or(line)
        .trim()
        .to_owned()
}

/// Reads how the command ended from its exit code, standard output and standard error.
#[must_use]
pub fn end_of(code: Option<i64>, stdout: &str, stderr: &str) -> End {
    match code {
        None => End::Cancelled,
        Some(0) => match serde_json::from_str::<Report>(stdout.trim()) {
            Ok(report) => End::Imported(report),
            Err(e) => End::Failed(format!("the result of the import could not be read: {e}")),
        },
        Some(1) => match serde_json::from_str::<Disagreements>(stdout.trim()) {
            Ok(d) => End::Disagree(d.disagreements),
            Err(_) => End::Failed(why(stderr)),
        },
        Some(2) => End::Refused(why(stderr)),
        Some(_) => End::Failed(why(stderr)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: &str = r#"{"instance":"/s/instance.mo2-import","profile":"Hardcore","enabled_mods":["A","B"],"plugins":["a.esp"],"load_order":["a.esp","b.esp"],"mods":3,"linked":10,"copied":0,"unmapped":[{"code":"import.mod-folder-missing","severity":"warning","subject":"C","message":"listed but no folder"}]}"#;

    #[test]
    fn the_command_names_the_three_folders_and_the_options_asked_for() {
        let c = import_command("/mo2", "/i", "/g", Some("Hardcore"), true);
        assert_eq!(c.id, "import-mo2");
        assert!(c.writes);
        assert_eq!(
            c.rest(),
            [
                "--mo2",
                "/mo2",
                "--instance",
                "/i",
                "--base",
                "/g",
                "--profile",
                "Hardcore",
                "--copy"
            ]
        );
        let c = import_command("/mo2", "/i", "/g", None, false);
        assert!(
            !c.rest().contains(&"--profile".to_owned()) && !c.rest().contains(&"--copy".to_owned())
        );
    }

    #[test]
    fn the_import_is_made_next_to_the_instance() {
        assert_eq!(staging_of("/s/instance"), "/s/instance.mo2-import");
        assert_eq!(staging_of("/s/instance/"), "/s/instance.mo2-import");
    }

    #[test]
    fn a_report_is_read_and_its_findings_keep_their_severity() {
        let End::Imported(r) = end_of(Some(0), REPORT, "") else {
            panic!("not imported");
        };
        assert_eq!((r.mods, r.enabled_mods.len(), r.linked), (3, 2, 10));
        assert_eq!(r.unmapped[0].severity_word(), "Warning");
        assert_eq!(r.unmapped[0].code, "import.mod-folder-missing");
    }

    #[test]
    fn disagreements_are_the_findings_of_exit_one() {
        let doc = r#"{"disagreements":[{"code":"import.order-differs","severity":"error","subject":"x.esp","message":"order"}]}"#;
        let End::Disagree(f) = end_of(Some(1), doc, "") else {
            panic!("not a disagreement");
        };
        assert_eq!(f[0].severity_word(), "Error");
        assert!(
            matches!(end_of(Some(1), "", "nvmod import-mo2: broke"), End::Failed(w) if w == "broke")
        );
    }

    #[test]
    fn a_refusal_and_a_failure_say_why_in_one_line() {
        let refused = "nvmod import-mo2: refused: the MO2 instance has no profile\n";
        assert_eq!(
            end_of(Some(2), "", refused),
            End::Refused("the MO2 instance has no profile".into())
        );
        let failed = "nvmod import-mo2: not enough space for the copy\n";
        assert_eq!(
            end_of(Some(4), "", failed),
            End::Failed("not enough space for the copy".into())
        );
    }

    #[test]
    fn a_stop_has_no_code_and_a_report_that_is_not_one_is_a_failure() {
        assert_eq!(end_of(None, "", ""), End::Cancelled);
        assert!(matches!(end_of(Some(0), "{}", ""), End::Failed(_)));
    }
}
