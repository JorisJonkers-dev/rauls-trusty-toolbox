// SPDX-License-Identifier: GPL-3.0-only
//! Checking a file that someone hands over as a Mod list (ADR-0023, #690): the limits on what is read, then the rules of
//! the format, with the line of a syntax problem and every broken rule at once. [`ModList::parse`] is the same format
//! check without the limits and the lines.

use serde::Serialize;

use crate::model::{ModList, SCHEMA};

/// The biggest file read: 2 MB.
pub const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// The most Mods a list may have.
pub const MAX_MODS: usize = 2000;
/// The most lines a file may have.
pub const MAX_LINES: usize = 30_000;

/// What kind of problem made a file unusable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Nothing is in the file.
    Empty,
    /// The file or its line count is over the limit.
    TooBig,
    /// The list has more Mods than a list may.
    TooManyMods,
    /// The text is not TOML, or a setting has the wrong type or an unknown name.
    Syntax,
    /// The `schema` line is missing or names another version.
    Schema,
    /// The list is for another game.
    Game,
    /// The file reads, but its contents break the rules of the format.
    Rules,
}

/// Why a file was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Refusal {
    /// The kind.
    pub kind: Kind,
    /// The line of a syntax problem, 1 based, when the TOML reader names one.
    pub line: Option<usize>,
    /// What is wrong, in a sentence.
    pub message: String,
    /// Every broken rule, one sentence each (for [`Kind::Rules`]).
    pub problems: Vec<String>,
}

impl Refusal {
    fn new(kind: Kind, message: impl Into<String>) -> Refusal {
        Refusal {
            kind,
            line: None,
            message: message.into(),
            problems: Vec::new(),
        }
    }
}

fn line_of(text: &str, e: &toml::de::Error) -> Option<usize> {
    let start = e.span()?.start.min(text.len());
    // The lines before the problem, then its own.
    Some(text[..start].matches('\n').count() + 1)
}

/// Checks the bytes of a file as a Mod list.
///
/// # Errors
/// A [`Refusal`] saying what is wrong.
pub fn check(bytes: &[u8]) -> Result<ModList, Refusal> {
    if bytes.is_empty() {
        return Err(Refusal::new(Kind::Empty, "the file is empty"));
    }
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Refusal::new(
            Kind::TooBig,
            format!(
                "the file is {} MB; a Mod list is at most {} MB",
                bytes.len() / (1024 * 1024),
                MAX_BYTES / (1024 * 1024)
            ),
        ));
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(Refusal::new(Kind::Syntax, "the file is not text"));
    };
    if text.trim().is_empty() {
        return Err(Refusal::new(Kind::Empty, "the file is empty"));
    }
    if text.lines().count() > MAX_LINES {
        return Err(Refusal::new(
            Kind::TooBig,
            format!("the file has more than {MAX_LINES} lines"),
        ));
    }
    let table: toml::Table = text.parse().map_err(|e: toml::de::Error| Refusal {
        line: line_of(text, &e),
        ..Refusal::new(Kind::Syntax, e.message().to_owned())
    })?;
    match table.get("schema").and_then(toml::Value::as_str) {
        None => {
            return Err(Refusal::new(
                Kind::Schema,
                "the Mod list has no `schema` line",
            ));
        }
        Some(SCHEMA) => {}
        Some(other) => {
            return Err(Refusal::new(
                Kind::Schema,
                format!("the Mod list is `{other}` and this raul reads `{SCHEMA}`"),
            ));
        }
    }
    if let Some(game) = table.get("game").and_then(toml::Value::as_str)
        && game != "fnv"
    {
        return Err(Refusal::new(
            Kind::Game,
            format!(
                "the Mod list is for `{game}`; raul reads lists for Fallout: New Vegas (`fnv`)"
            ),
        ));
    }
    // Read again from the text, so that a setting of the wrong kind names its line too.
    let list: ModList = toml::from_str(text).map_err(|e: toml::de::Error| Refusal {
        line: line_of(text, &e),
        ..Refusal::new(Kind::Syntax, e.message().to_owned())
    })?;
    if list.mods.len() > MAX_MODS {
        return Err(Refusal::new(
            Kind::TooManyMods,
            format!(
                "the list has {} Mods; a list has at most {MAX_MODS}",
                list.mods.len()
            ),
        ));
    }
    let problems = list.problems();
    if problems.is_empty() {
        Ok(list)
    } else {
        Err(Refusal {
            problems,
            ..Refusal::new(Kind::Rules, "the Mod list breaks the rules of the format")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    const OK: &str = r#"
schema = "raul-modlist/1"
id = "tiny"
name = "Tiny"
game = "fnv"
target = "vanilla"
plugins = "loot"
[[mods]]
id = "a"
name = "A"
source = { type = "manual" }
"#;

    fn refused(text: &str) -> Refusal {
        check(text.as_bytes()).unwrap_err()
    }

    #[test]
    fn a_good_list_passes() {
        assert_eq!(check(OK.as_bytes()).unwrap().id, "tiny");
    }

    #[test]
    fn nothing_and_too_much_are_refused_before_reading() {
        assert_eq!(check(b"").unwrap_err().kind, Kind::Empty);
        assert_eq!(refused("  \n \n").kind, Kind::Empty);
        let big = vec![b'#'; usize::try_from(MAX_BYTES).unwrap() + 1];
        assert_eq!(check(&big).unwrap_err().kind, Kind::TooBig);
        assert_eq!(refused(&"#\n".repeat(MAX_LINES + 1)).kind, Kind::TooBig);
        assert_eq!(check(&[0xff, 0xfe]).unwrap_err().kind, Kind::Syntax);
    }

    #[test]
    fn a_syntax_problem_names_its_line() {
        let r = refused("schema = \"raul-modlist/1\"\nid = \"x\"\nthis is not toml\n");
        assert_eq!(r.kind, Kind::Syntax);
        assert_eq!(r.line, Some(3), "{r:?}");
    }

    #[test]
    fn another_schema_or_game_is_named() {
        assert_eq!(refused("id = \"x\"\n").kind, Kind::Schema);
        let r = refused(&OK.replace("raul-modlist/1", "raul-modlist/2"));
        assert!(r.message.contains("raul-modlist/2"));
        let g = refused(&OK.replace("fnv", "fo4"));
        assert_eq!((g.kind, g.message.contains("fo4")), (Kind::Game, true));
    }

    #[test]
    fn a_setting_of_the_wrong_kind_is_a_syntax_problem_with_its_line() {
        let r = refused(&OK.replace("name = \"Tiny\"", "name = 5"));
        assert_eq!(r.kind, Kind::Syntax);
        assert!(r.line.is_some(), "{r:?}");
    }

    #[test]
    fn every_broken_rule_is_listed_at_once() {
        let text = OK
            .replace("id = \"tiny\"", "id = \"Not A Slug\"")
            .replace("id = \"a\"", "id = \"a\"\ngroup = \"nowhere\"");
        let r = refused(&text);
        assert_eq!(r.kind, Kind::Rules);
        assert_eq!(r.problems.len(), 2, "{r:?}");
    }

    #[test]
    fn more_mods_than_a_list_may_have_are_refused() {
        let mut text = OK.to_owned();
        for i in 0..=MAX_MODS {
            let _ = write!(
                text,
                "[[mods]]\nid = \"m{i}\"\nname = \"M\"\nsource = {{ type = \"manual\" }}\n"
            );
        }
        assert_eq!(refused(&text).kind, Kind::TooManyMods);
    }
}
