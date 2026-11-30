// SPDX-License-Identifier: GPL-3.0-only
//! The toolkit-free state of the Mod lists tab of the Mods page (ADR-0023, #690): the lists raul carries
//! (`raul modlist list`), what is in one (`modlist show`), what the Profile has and lacks of it (`modlist plan`), what an
//! install would put in (`modlist install --dry-run`), the install itself, and the files a person downloads by hand
//! (`modlist watch`).
//!
//! Every number and name on the page comes from those answers. The rows of a plan are the list's own Mods, in the
//! list's own order; nothing here makes up an id, a size or a file name.

use super::settings::Command;
use serde_json::Value;

/// The most rows one group shows before "Show N more".
pub const GROUP_CAP: usize = 40;
/// The most rows all groups show together while a search or a filter is on.
pub const FILTER_CAP: usize = 120;
/// The pages "Open next N pages" opens at once.
pub const OPEN_AT_ONCE: usize = 10;

/// `raul modlist list --instance <dir>`: the lists raul carries and the ones imported into the Instance.
pub fn list_command(instance: &str) -> Command {
    Command::read(
        "modlist-list",
        2,
        &["modlist", "list", "--instance", instance],
    )
}

/// `raul modlist check <file>`: reads a file as a Mod list; nothing is written.
pub fn check_command(file: &str) -> Command {
    Command::read("modlist-check", 2, &["modlist", "check", file])
}

/// How a list that is imported meets one of the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dup {
    /// Nothing of that name is there, or the person has not chosen.
    #[default]
    None,
    /// The new one takes the place of the one in My lists.
    Replace,
    /// Both are kept: the new one gets a number after its id and name.
    Both,
}

/// `raul modlist import <file> --instance <dir> [--replace|--keep-both]`: keeps a checked file in My lists.
pub fn import_command(file: &str, instance: &str, dup: Dup) -> Command {
    let mut words = vec!["modlist", "import", file, "--instance", instance];
    match dup {
        Dup::None => {}
        Dup::Replace => words.push("--replace"),
        Dup::Both => words.push("--keep-both"),
    }
    Command::write("modlist-import", 2, &words)
}

/// `raul modlist remove <id> --instance <dir>`: takes a list out of My lists.
pub fn remove_command(id: &str, instance: &str) -> Command {
    Command::write(
        "modlist-remove",
        2,
        &["modlist", "remove", id, "--instance", instance],
    )
}

/// What an export is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Made {
    /// New Vegas alone.
    #[default]
    Vanilla,
    /// With Tale of Two Wastelands.
    Ttw,
}

impl Made {
    /// The word of `--target`.
    pub fn word(self) -> &'static str {
        match self {
            Made::Vanilla => "vanilla",
            Made::Ttw => "ttw",
        }
    }
}

/// `raul modlist export --instance <dir> [--profile <name>] --id <slug> --name <text> --target <word> -o <file>`.
pub fn export_command(
    instance: &str,
    profile: Option<&str>,
    name: &str,
    target: Made,
    file: &str,
) -> Command {
    let slug = slug_of(name);
    let mut words = vec!["modlist", "export", "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    words.extend([
        "--id",
        &slug,
        "--name",
        name,
        "--target",
        target.word(),
        "-o",
        file,
    ]);
    Command::read("modlist-export", 2, &words)
}

/// The id a list name makes: a to z, 0 to 9 and `-`, never empty.
pub fn slug_of(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        "my-list".to_owned()
    } else {
        out
    }
}

/// `raul modlist show <list>`: what is in a list.
pub fn show_command(list: &str) -> Command {
    Command::read("modlist-show", 2, &["modlist", "show", list])
}

/// `raul modlist plan <list> --instance <dir> [--profile <name>]`: what the Profile has and lacks.
pub fn plan_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "plan", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    Command::read("modlist-plan", 2, &words)
}

/// `raul modlist install <list> ... --dry-run`: what an install would put in; nothing is written.
pub fn preview_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    super::setup::list_preview_command(list, instance, profile)
}

/// `raul modlist install <list> ... --no-sort`: puts in the Mods whose archive is in the downloads folder, in the
/// list's order. The sort of the plugins is the Load order page's.
pub fn install_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    super::setup::list_install_command(list, instance, profile)
}

/// `raul modlist watch <list> ... --once`: takes in the archives of the list that are in the download folders now.
pub fn watch_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "watch", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    words.push("--once");
    Command::read("modlist-watch", 2, &words)
}

/// One list of `raul modlist list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// The id.
    pub id: String,
    /// What a person reads.
    pub name: String,
    /// How many Mods it has.
    pub mods: usize,
    /// The file of a list from My lists; `None` for a list raul carries.
    pub path: Option<String>,
}

impl Summary {
    /// What the other commands are given for this list: its file for one of My lists, its id for a bundled one.
    pub fn arg(&self) -> &str {
        self.path.as_deref().unwrap_or(&self.id)
    }
}

/// Reads what `raul modlist list --json` printed: the lists raul carries, then the ones of My lists.
///
/// # Errors
/// When it is not that document.
pub fn parse_lists(stdout: &str) -> Result<Vec<Summary>, String> {
    let v = json(stdout)?;
    let read = |key: &str, own: bool| -> Result<Vec<Summary>, String> {
        let rows = v.get(key).and_then(Value::as_array);
        if rows.is_none() && !own {
            return Err("the answer has no lists".to_owned());
        }
        rows.map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|r| {
                Ok(Summary {
                    id: text(r, "id").ok_or("a list has no id")?,
                    name: text(r, "name").ok_or("a list has no name")?,
                    mods: count(r, "mods"),
                    path: own.then(|| text(r, "path")).flatten(),
                })
            })
            .collect()
    };
    let mut all = read("lists", false)?;
    all.extend(read("own", true)?);
    Ok(all)
}

/// Why a file is not a Mod list, as `raul modlist check` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The file could not be read at all.
    Unreadable,
    /// Nothing is in it.
    Empty,
    /// It is over the size or line limit.
    TooBig,
    /// It has more Mods than a list may.
    TooManyMods,
    /// It is not TOML, or a setting is of the wrong kind.
    Syntax,
    /// No `schema` line, or another version.
    Schema,
    /// Another game.
    Game,
    /// It reads, but breaks rules of the format.
    Rules,
}

/// A file that was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The kind of problem.
    pub why: Why,
    /// The line of a syntax problem.
    pub line: Option<usize>,
    /// The command's sentence.
    pub message: String,
    /// Every broken rule.
    pub problems: Vec<String>,
}

impl Refusal {
    /// What the title says.
    pub fn title(&self) -> String {
        match self.why {
            Why::Syntax => "This is not a Mod list file".to_owned(),
            Why::Schema => "This list uses another format".to_owned(),
            Why::Game => "This list is for another game".to_owned(),
            Why::Empty => "This file is empty".to_owned(),
            Why::TooBig | Why::TooManyMods => "This file is too big".to_owned(),
            Why::Unreadable => "This file could not be read".to_owned(),
            Why::Rules => {
                let n = self.problems.len();
                format!("This list breaks {n} rule{}", if n == 1 { "" } else { "s" })
            }
        }
    }

    /// The detail under the title: the line of a syntax problem, else the command's sentence.
    pub fn detail(&self) -> String {
        match (self.why, self.line) {
            (Why::Syntax, Some(line)) => format!("Line {line}: {}", capital(&self.message)),
            (Why::Rules, _) => {
                "Fix them in the file, then pick it again. All of them are listed.".to_owned()
            }
            _ => capital(&self.message),
        }
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| {
        let mut out: String = f.to_uppercase().collect();
        out.push_str(c.as_str());
        if !out.ends_with('.') {
            out.push('.');
        }
        out
    })
}

/// Reads what `raul modlist check --json` printed: the list, or why the file is not one.
///
/// # Errors
/// The outer error is for an answer that is not that document; the inner one is the refusal.
pub fn parse_check(stdout: &str) -> Result<Result<ListDoc, Refusal>, String> {
    let v = json(stdout)?;
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        let list = v.get("list").ok_or("the answer has no list")?;
        return parse_list(&list.to_string()).map(Ok);
    }
    let why = match text(&v, "kind").as_deref() {
        Some("unreadable") => Why::Unreadable,
        Some("empty") => Why::Empty,
        Some("too-big") => Why::TooBig,
        Some("too-many-mods") => Why::TooManyMods,
        Some("syntax") => Why::Syntax,
        Some("schema") => Why::Schema,
        Some("game") => Why::Game,
        Some("rules") => Why::Rules,
        other => {
            return Err(format!(
                "a kind of refusal this Toolbox does not know: {other:?}"
            ));
        }
    };
    Ok(Err(Refusal {
        why,
        line: v
            .get("line")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok()),
        message: text(&v, "message").unwrap_or_default(),
        problems: v
            .get("problems")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|p| p.as_str().map(str::to_owned))
                    .collect()
            }),
    }))
}

/// What `raul modlist import --json` kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// Its id in My lists.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whether it took the place of one.
    pub replaced: bool,
}

/// Reads what `raul modlist import --json` printed.
///
/// # Errors
/// When it is not that document, or says the import did not happen (its message).
pub fn parse_import(stdout: &str) -> Result<Imported, String> {
    let v = json(stdout)?;
    if v.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(text(&v, "message").unwrap_or_else(|| "the list was not kept".to_owned()));
    }
    Ok(Imported {
        id: text(&v, "id").ok_or("the answer has no id")?,
        name: text(&v, "name").ok_or("the answer has no name")?,
        replaced: v.get("replaced").and_then(Value::as_bool).unwrap_or(false),
    })
}

/// What `raul modlist export --json` wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exported {
    /// The list's name.
    pub name: String,
    /// How many Mods are in it.
    pub mods: usize,
    /// How many are listed as by hand, with no Nexus id.
    pub by_hand: usize,
    /// The file.
    pub path: String,
}

/// Reads what `raul modlist export --json -o <file>` printed.
///
/// # Errors
/// When it is not that document.
pub fn parse_export(stdout: &str) -> Result<Exported, String> {
    let v = json(stdout)?;
    Ok(Exported {
        name: text(&v, "name").ok_or("the answer has no name")?,
        mods: count(&v, "mods"),
        by_hand: count(&v, "by_hand"),
        path: text(&v, "path").ok_or("the answer names no file")?,
    })
}

/// Reads what `raul modlist remove --json` printed.
///
/// # Errors
/// The command's message when it did not remove, or when the answer is not that document.
pub fn parse_removed(stdout: &str) -> Result<String, String> {
    let v = json(stdout)?;
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        text(&v, "id").ok_or_else(|| "the answer has no id".to_owned())
    } else {
        Err(text(&v, "message").unwrap_or_else(|| "the list was not removed".to_owned()))
    }
}

/// Where a Mod comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// A file on Nexus Mods.
    Nexus,
    /// A direct download from another site, checked by its hash.
    Site,
    /// A file the person finds.
    ByHand,
    /// Built from the person's own files (Tale of Two Wastelands).
    Tool,
    /// Generated by a Component once the others are in.
    Generated,
    /// One of raul's own add-ons.
    Addon,
}

impl Where {
    /// What the row says.
    pub fn label(self) -> &'static str {
        match self {
            Where::Nexus => "Nexus Mods",
            Where::Site => "Mod site",
            Where::ByHand => "By hand",
            Where::Tool => "Built from your files",
            Where::Generated => "Built by the Toolbox",
            Where::Addon => "Made by raul",
        }
    }

    /// Whether there is nothing to download.
    pub fn is_built(self) -> bool {
        matches!(self, Where::Tool | Where::Generated | Where::Addon)
    }
}

/// One Mod of a list, as `raul modlist show` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMod {
    /// Its id in the list.
    pub id: String,
    /// Its folder name.
    pub name: String,
    /// The id of its group.
    pub group: Option<String>,
    /// Whether the list leaves it on.
    pub enabled: bool,
    /// Why the list switches it off.
    pub why_off: Option<String>,
    /// Where it comes from.
    pub from: Where,
    /// The archive's name, when the list knows it.
    pub file: Option<String>,
    /// The archive's size in bytes, when the list knows it.
    pub size: Option<u64>,
    /// The page to open: the Mod's Nexus page, its site, or the by-hand source.
    pub page: Option<String>,
    /// A remark for the person.
    pub note: Option<String>,
}

/// A group of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Its id.
    pub id: String,
    /// What a person reads.
    pub title: String,
}

/// A list, as `raul modlist show` reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListDoc {
    /// The id.
    pub id: String,
    /// The name.
    pub name: String,
    /// What it says about itself.
    pub description: Option<String>,
    /// The games it needs, for example `fnv`.
    pub requires: Vec<String>,
    /// Its groups, in order.
    pub groups: Vec<Group>,
    /// Its Mods, in the list's order (the first goes in first).
    pub mods: Vec<ListMod>,
}

impl ListDoc {
    /// Whether the list needs Tale of Two Wastelands: it has a Mod that a Component builds from the person's own
    /// files, and Tale of Two Wastelands is the one such Mod a list can hold (`ttwright-rs`).
    pub fn needs_ttw(&self) -> bool {
        self.mods.iter().any(|m| m.from == Where::Tool)
    }

    /// The size of the archives together, when the list knows the size of every one it has to download.
    pub fn total_bytes(&self) -> Option<u64> {
        let mut total = 0_u64;
        for m in self.mods.iter().filter(|m| !m.from.is_built()) {
            total = total.checked_add(m.size?)?;
        }
        (total > 0).then_some(total)
    }
}

/// Reads what `raul modlist show --json` printed.
///
/// # Errors
/// When it is not a Mod list.
pub fn parse_list(stdout: &str) -> Result<ListDoc, String> {
    let v = json(stdout)?;
    let mods = v
        .get("mods")
        .and_then(Value::as_array)
        .ok_or("the answer has no mods")?;
    Ok(ListDoc {
        id: text(&v, "id").ok_or("the list has no id")?,
        name: text(&v, "name").ok_or("the list has no name")?,
        description: text(&v, "description"),
        requires: v
            .get("requires")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|r| r.as_str().map(str::to_owned))
                    .collect()
            }),
        groups: v
            .get("groups")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|g| {
                        Some(Group {
                            id: text(g, "id")?,
                            title: text(g, "title")?,
                        })
                    })
                    .collect()
            }),
        mods: mods.iter().map(list_mod).collect::<Result<Vec<_>, _>>()?,
    })
}

fn list_mod(m: &Value) -> Result<ListMod, String> {
    let source = m.get("source").ok_or("a Mod has no source")?;
    let kind = text(source, "type").ok_or("a source has no type")?;
    let (from, page, file, size) = match kind.as_str() {
        "nexus" => (
            Where::Nexus,
            nexus_page(source),
            text(source, "file_name"),
            source.get("size").and_then(Value::as_u64),
        ),
        "url" => (
            Where::Site,
            text(source, "url"),
            text(source, "file_name"),
            None,
        ),
        "manual" => (
            Where::ByHand,
            text(source, "url"),
            text(source, "file_name"),
            None,
        ),
        "tool" => (Where::Tool, None, None, None),
        "generated" => (Where::Generated, None, None, None),
        "addon" => (Where::Addon, None, None, None),
        other => {
            return Err(format!(
                "a source of a kind this Toolbox does not know: {other}"
            ));
        }
    };
    Ok(ListMod {
        id: text(m, "id").ok_or("a Mod has no id")?,
        name: text(m, "name").ok_or("a Mod has no name")?,
        group: text(m, "group"),
        enabled: m.get("enabled").and_then(Value::as_bool).unwrap_or(true),
        why_off: text(m, "why_off"),
        from,
        file,
        size,
        page,
        note: text(m, "note"),
    })
}

/// The Nexus page of a Mod: the file's page when the file id is known, else the Mod's files. This is what
/// `raul_modlist::plan::nexus_page` builds, so the row and `raul modlist fetch` open the same address.
fn nexus_page(source: &Value) -> Option<String> {
    let game = text(source, "game")?;
    let id = source.get("mod").and_then(Value::as_u64)?;
    let file = source.get("file").and_then(Value::as_u64);
    Some(match file {
        Some(f) => format!("https://www.nexusmods.com/{game}/mods/{id}?tab=files&file_id={f}"),
        None => format!("https://www.nexusmods.com/{game}/mods/{id}?tab=files"),
    })
}

/// Where a Mod stands in the Profile, from `raul modlist plan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// The Profile has it.
    Present,
    /// The Profile lacks it and the list wants it.
    Missing,
    /// The list switches it off, so nothing is needed.
    Skipped,
}

/// One line of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanItem {
    /// Its place in the list, 1 first.
    pub position: usize,
    /// Its id.
    pub id: String,
    /// Where it stands.
    pub stand: Stand,
    /// The page to open for a Mod that has to be downloaded.
    pub page: Option<String>,
}

/// What the Profile has and lacks of a list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Every Mod of the list, in order.
    pub items: Vec<PlanItem>,
}

/// Reads what `raul modlist plan --json` printed.
///
/// # Errors
/// When it is not a plan.
pub fn parse_plan(stdout: &str) -> Result<Plan, String> {
    let v = json(stdout)?;
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .ok_or("the answer has no items")?;
    items
        .iter()
        .map(|i| {
            let stand = match i.get("state").and_then(Value::as_str) {
                Some("present") => Stand::Present,
                Some("missing") => Stand::Missing,
                Some("skipped") => Stand::Skipped,
                other => return Err(format!("a state this Toolbox does not know: {other:?}")),
            };
            let acquire = i.get("acquire").filter(|a| !a.is_null());
            let page = acquire.and_then(|a| text(a, "page").or_else(|| text(a, "url")));
            Ok(PlanItem {
                position: count(i, "position"),
                id: text(i, "id").ok_or("an item has no id")?,
                stand,
                page,
            })
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|items| Plan { items })
}

/// What happened to one step of an install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepResult {
    /// A dry run: it would go in.
    Would,
    /// It went in.
    Installed,
    /// Its installer asks questions; it stays staged.
    Asks,
    /// It did not go in; why.
    Failed(String),
}

/// One step of an install: a Mod whose archive is in the downloads folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The Mod's id in the list.
    pub id: String,
    /// The archive.
    pub archive: String,
    /// What happened (or would).
    pub result: StepResult,
}

/// What `raul modlist install --json` printed, for a dry run or a run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Install {
    /// The Profile it went into.
    pub profile: String,
    /// The steps.
    pub steps: Vec<Step>,
    /// How many Mods the Profile had already.
    pub present: usize,
}

impl Install {
    /// How many steps went in.
    pub fn installed(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.result == StepResult::Installed)
            .count()
    }

    /// The steps that did not go in because they failed.
    pub fn failed(&self) -> impl Iterator<Item = (&Step, &str)> {
        self.steps.iter().filter_map(|s| match &s.result {
            StepResult::Failed(why) => Some((s, why.as_str())),
            _ => None,
        })
    }

    /// How many steps wait for answers.
    pub fn asking(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.result == StepResult::Asks)
            .count()
    }
}

/// Reads what `raul modlist install --json` printed.
///
/// # Errors
/// When it is not that document.
pub fn parse_install(stdout: &str) -> Result<Install, String> {
    let v = json(stdout)?;
    let steps = v
        .get("steps")
        .and_then(Value::as_array)
        .ok_or("the answer has no steps")?;
    Ok(Install {
        profile: text(&v, "profile").unwrap_or_default(),
        present: count(&v, "present"),
        steps: steps
            .iter()
            .map(|s| {
                let result = match s.get("result").and_then(Value::as_str) {
                    Some("would-install") => StepResult::Would,
                    Some("installed") => StepResult::Installed,
                    Some("needs-answers") => StepResult::Asks,
                    Some("failed") => StepResult::Failed(
                        text(s, "why").unwrap_or_else(|| "it did not go in".to_owned()),
                    ),
                    other => return Err(format!("a result this Toolbox does not know: {other:?}")),
                };
                Ok(Step {
                    id: text(s, "id").ok_or("a step has no id")?,
                    archive: text(s, "archive").unwrap_or_default(),
                    result,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
    })
}

/// What `raul modlist watch --once` said about the files it found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Watched {
    /// Files it took in: the file and the Mod it is.
    pub found: Vec<(String, String)>,
    /// Files it refused: the Mod's id, and why (the words of the command).
    pub refused: Vec<(String, String)>,
    /// How many Mods it still waits for, when it says so.
    pub wanted: Option<usize>,
}

/// Reads what `raul modlist watch --once --json` printed: the files taken in, the files refused and how many Mods are
/// still wanted.
///
/// # Errors
/// When it is not that document.
pub fn parse_watch(stdout: &str) -> Result<Watched, String> {
    let v = json(stdout)?;
    let list = |key: &str| {
        v.get(key)
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice)
    };
    Ok(Watched {
        found: list("found")
            .iter()
            .filter_map(|f| Some((text(f, "file")?, text(f, "name")?)))
            .collect(),
        refused: list("refused")
            .iter()
            .filter_map(|r| {
                let file = text(r, "file")?;
                let why = text(r, "why")?;
                let said = why.trim_end_matches('.');
                // The command's own reason starts with the file's name when it is about its size or checksum.
                let words = if said.starts_with(&file) {
                    format!("{said}. It was not used.")
                } else {
                    format!("The file {file}: {said}. It was not used.")
                };
                Some((text(r, "id")?, words))
            })
            .collect(),
        wanted: v
            .get("wanted")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok()),
    })
}

/// How a row of the plan stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The Profile has it.
    Present,
    /// Its archive is in the downloads folder: the install puts it in.
    Ready,
    /// It has to be downloaded.
    ToDownload,
    /// Built from the person's files, by raul or by a Component: nothing to download.
    Built,
    /// The list switches it off and it has no archive here: nothing is needed.
    Off,
    /// It did not go in; why.
    Failed(String),
    /// Its installer asks questions.
    Asks,
}

/// One row of the plan view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRow {
    /// The Mod, as the list has it.
    pub item: ListMod,
    /// Its place in the list, 1 first.
    pub position: usize,
    /// Where it stands.
    pub row: Row,
    /// The page to open, from the plan (the list's own when the plan has none).
    pub page: Option<String>,
}

impl PlanRow {
    /// Whether the list switches it off and the Profile does not have it yet.
    pub fn off(&self) -> bool {
        !self.item.enabled && self.row != Row::Present
    }
}

/// What one run left behind that the next read of the Profile does not show: the Mods that failed or ask questions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Overlay {
    /// Mod id and the reason it did not go in.
    pub failed: Vec<(String, String)>,
    /// Mod ids whose installer asks questions.
    pub asking: Vec<String>,
}

impl Overlay {
    /// What a finished run leaves.
    pub fn of(run: &Install) -> Overlay {
        Overlay {
            failed: run
                .failed()
                .map(|(s, why)| (s.id.clone(), why.to_owned()))
                .collect(),
            asking: run
                .steps
                .iter()
                .filter(|s| s.result == StepResult::Asks)
                .map(|s| s.id.clone())
                .collect(),
        }
    }
}

/// The plan view's rows: the list's Mods with where each stands, from the three answers.
pub fn rows(list: &ListDoc, plan: &Plan, preview: &Install, overlay: &Overlay) -> Vec<PlanRow> {
    list.mods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let item = plan.items.iter().find(|p| p.id == m.id);
            let row = if item.is_some_and(|p| p.stand == Stand::Present) {
                Row::Present
            } else if let Some((_, why)) = overlay.failed.iter().find(|(id, _)| *id == m.id) {
                Row::Failed(why.clone())
            } else if overlay.asking.contains(&m.id) {
                Row::Asks
            } else if preview.steps.iter().any(|s| s.id == m.id) {
                Row::Ready
            } else if item.is_some_and(|p| p.stand == Stand::Skipped) {
                Row::Off
            } else if m.from.is_built() {
                Row::Built
            } else {
                Row::ToDownload
            };
            PlanRow {
                position: item.map_or(i + 1, |p| p.position.max(1)),
                page: item.and_then(|p| p.page.clone()).or_else(|| m.page.clone()),
                item: m.clone(),
                row,
            }
        })
        .collect()
}

/// The four tiles of the plan view, and the counts of the filter chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Every Mod of the list.
    pub all: usize,
    /// The Profile has it.
    pub present: usize,
    /// The archive is here: ready, or failed or asking after a run (they are staged too).
    pub ready: usize,
    /// Still to download.
    pub to_download: usize,
    /// Switched off by the list and not in the Profile.
    pub off: usize,
    /// Failed in the last run.
    pub failed: usize,
    /// Asking questions after the last run.
    pub asking: usize,
}

impl Counts {
    /// The counts of `rows`.
    pub fn of(rows: &[PlanRow]) -> Counts {
        let n = |f: &dyn Fn(&PlanRow) -> bool| rows.iter().filter(|r| f(r)).count();
        Counts {
            all: rows.len(),
            present: n(&|r| r.row == Row::Present),
            ready: n(&|r| matches!(r.row, Row::Ready | Row::Failed(_) | Row::Asks)),
            to_download: n(&|r| r.row == Row::ToDownload),
            off: n(&PlanRow::off),
            failed: n(&|r| matches!(r.row, Row::Failed(_))),
            asking: n(&|r| r.row == Row::Asks),
        }
    }

    /// The Mods an install would put in: the ready ones, without the failed and the asking.
    pub fn installable(&self) -> usize {
        self.ready - self.failed - self.asking
    }
}

/// The filter chips of the plan view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Everything.
    #[default]
    All,
    /// Archive here.
    Ready,
    /// Still to download.
    ToDownload,
    /// In the Profile.
    Present,
    /// Switched off by the list.
    Off,
}

impl Filter {
    /// Every chip, left to right.
    pub const ALL: [Filter; 5] = [
        Filter::All,
        Filter::Ready,
        Filter::ToDownload,
        Filter::Present,
        Filter::Off,
    ];

    /// What the chip says, without its count.
    pub fn label(self) -> &'static str {
        match self {
            Filter::All => "All",
            Filter::Ready => "Ready",
            Filter::ToDownload => "To download",
            Filter::Present => "Present",
            Filter::Off => "Off",
        }
    }

    /// The count the chip shows.
    pub fn count(self, c: &Counts) -> usize {
        match self {
            Filter::All => c.all,
            Filter::Ready => c.ready,
            Filter::ToDownload => c.to_download,
            Filter::Present => c.present,
            Filter::Off => c.off,
        }
    }

    /// Whether `row` passes the chip.
    pub fn passes(self, row: &PlanRow) -> bool {
        match self {
            Filter::All => true,
            Filter::Ready => matches!(row.row, Row::Ready | Row::Failed(_) | Row::Asks),
            Filter::ToDownload => row.row == Row::ToDownload,
            Filter::Present => row.row == Row::Present,
            Filter::Off => row.off(),
        }
    }
}

/// Whether `row` matches the search and the chip.
pub fn matches(row: &PlanRow, query: &str, filter: Filter) -> bool {
    filter.passes(row)
        && (query.is_empty() || row.item.name.to_lowercase().contains(&query.to_lowercase()))
}

/// How many rows of a group show: `cap` of what is left of the filtered cap, or all when "Show more" was pressed.
pub fn shown(visible: usize, filtered: bool, more: bool, so_far: usize) -> usize {
    if filtered {
        visible.min(FILTER_CAP.saturating_sub(so_far))
    } else if more {
        visible
    } else {
        visible.min(GROUP_CAP)
    }
}

/// The pages "Open next 10 pages" opens: the Mods still to download that have a page and are not waited for, in
/// the list's order.
pub fn next_pages<'a>(rows: &'a [PlanRow], waiting: &[String]) -> Vec<&'a PlanRow> {
    rows.iter()
        .filter(|r| {
            r.row == Row::ToDownload
                && matches!(r.item.from, Where::Nexus | Where::Site)
                && r.page.is_some()
                && !waiting.contains(&r.item.id)
        })
        .take(OPEN_AT_ONCE)
        .collect()
}

/// Whether an address may be opened in the browser: only http and https, as `raul modlist fetch` does.
pub fn openable(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// A size in plain words: `47.3 GB`, `520 MB`.
#[allow(clippy::cast_precision_loss)] // a figure for people, rounded to a tenth
pub fn size_words(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

fn json(stdout: &str) -> Result<Value, String> {
    serde_json::from_str(stdout.trim()).map_err(|e| format!("not a Mod list answer: {e}"))
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn count(v: &Value, key: &str) -> usize {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{
      "schema":"raul-modlist/1","id":"synthetic","name":"Synthetic","description":"A made-up list.",
      "game":"newvegas","target":"ttw","plugins":"loot","requires":["fnv","fo3"],
      "groups":[{"id":"a","title":"Group A"},{"id":"b","title":"Group B"}],
      "mods":[
        {"id":"one","name":"One","group":"a","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":10,"file":20,"file_name":"one.7z","size":2000000}},
        {"id":"two","name":"Two","group":"a","enabled":false,"why_off":"Replaced","source":{"type":"url","url":"https://example.org/two","sha256":"00","file_name":"two.7z"}},
        {"id":"three","name":"Three","group":"b","enabled":true,"note":"Ask the author.","source":{"type":"manual","url":"https://example.org/page","file_name":"three.7z"}},
        {"id":"four","name":"Four","group":"b","enabled":true,"source":{"type":"tool","tool":"ttw"}}
      ]}"#;

    fn doc() -> ListDoc {
        parse_list(LIST).unwrap()
    }

    fn plan_of(states: [&str; 4]) -> Plan {
        let items: Vec<String> = ["one", "two", "three", "four"]
            .iter()
            .zip(states)
            .enumerate()
            .map(|(i, (id, st))| {
                format!(
                    r#"{{"position":{},"id":"{id}","name":"x","group":null,"state":"{st}","acquire":null}}"#,
                    i + 1
                )
            })
            .collect();
        parse_plan(&format!(
            r#"{{"list":"synthetic","name":"S","counts":{{}},"items":[{}]}}"#,
            items.join(",")
        ))
        .unwrap()
    }

    fn preview(ids: &[&str]) -> Install {
        let steps: Vec<String> = ids
            .iter()
            .map(|id| {
                format!(
                    r#"{{"id":"{id}","name":"x","archive":"{id}.7z","result":"would-install"}}"#
                )
            })
            .collect();
        parse_install(&format!(
            r#"{{"list":"synthetic","profile":"Default","dry_run":true,"present":0,"steps":[{}],"missing":[],"elsewhere":[]}}"#,
            steps.join(",")
        ))
        .unwrap()
    }

    #[test]
    fn the_lists_the_toolbox_carries_are_read_from_modlist_list() {
        let lists =
            parse_lists(r#"{"lists":[{"id":"beautiful","name":"Beautiful","mods":332}]}"#).unwrap();
        assert_eq!(
            lists,
            vec![Summary {
                id: "beautiful".into(),
                name: "Beautiful".into(),
                mods: 332,
                path: None
            }]
        );
        assert!(parse_lists("nothing").is_err());
        assert!(parse_lists(r#"{"other":1}"#).is_err());
    }

    #[test]
    fn a_list_is_read_with_its_groups_sources_pages_and_what_it_needs() {
        let d = doc();
        assert_eq!(d.name, "Synthetic");
        assert!(d.needs_ttw());
        assert_eq!(d.groups.len(), 2);
        let one = &d.mods[0];
        assert_eq!(one.from, Where::Nexus);
        assert_eq!(
            one.page.as_deref(),
            Some("https://www.nexusmods.com/newvegas/mods/10?tab=files&file_id=20")
        );
        assert_eq!(
            (one.file.as_deref(), one.size),
            (Some("one.7z"), Some(2_000_000))
        );
        let two = &d.mods[1];
        assert!(!two.enabled);
        assert_eq!(two.why_off.as_deref(), Some("Replaced"));
        assert_eq!(two.from, Where::Site);
        assert_eq!(d.mods[2].from, Where::ByHand);
        assert_eq!(d.mods[2].note.as_deref(), Some("Ask the author."));
        assert_eq!(d.mods[3].from, Where::Tool);
        assert!(d.mods[3].from.is_built() && d.mods[3].page.is_none());
        assert!(
            parse_list(
                r#"{"id":"x","name":"X","mods":[{"id":"a","name":"A","source":{"type":"zip"}}]}"#
            )
            .is_err()
        );
    }

    #[test]
    fn the_size_is_given_only_when_the_list_knows_every_download() {
        assert_eq!(doc().total_bytes(), None, "the other sources carry no size");
        let mut d = doc();
        d.mods
            .retain(|m| m.from == Where::Nexus || m.from.is_built());
        assert_eq!(d.total_bytes(), Some(2_000_000));
        assert_eq!(size_words(47_300_000_000), "47.3 GB");
        assert_eq!(size_words(520_000_000), "520 MB");
    }

    #[test]
    fn the_rows_say_where_each_mod_stands() {
        let d = doc();
        let r = rows(
            &d,
            &plan_of(["present", "skipped", "missing", "missing"]),
            &preview(&["three"]),
            &Overlay::default(),
        );
        let stands: Vec<&Row> = r.iter().map(|x| &x.row).collect();
        assert_eq!(stands, [&Row::Present, &Row::Off, &Row::Ready, &Row::Built]);
        let c = Counts::of(&r);
        assert_eq!(
            (c.all, c.present, c.ready, c.to_download, c.off),
            (4, 1, 1, 0, 1),
            "Two is off and not present: nothing is needed for it"
        );
        assert_eq!(c.installable(), 1);
        assert!(r[1].off() && !r[0].off());
    }

    #[test]
    fn a_run_leaves_the_failed_and_the_asking_marked_and_they_count_as_ready() {
        let d = doc();
        let run = parse_install(
            r#"{"profile":"Default","present":0,"dry_run":false,"steps":[
              {"id":"one","archive":"one.7z","result":"installed"},
              {"id":"three","archive":"three.7z","result":"needs-answers"},
              {"id":"two","archive":"two.7z","result":"failed","why":"The archive ends too early."}]}"#,
        )
        .unwrap();
        assert_eq!(run.installed(), 1);
        assert_eq!(run.asking(), 1);
        assert_eq!(run.failed().count(), 1);
        let overlay = Overlay::of(&run);
        let r = rows(
            &d,
            &plan_of(["present", "missing", "missing", "missing"]),
            &preview(&["two", "three"]),
            &overlay,
        );
        assert_eq!(r[1].row, Row::Failed("The archive ends too early.".into()));
        assert_eq!(r[2].row, Row::Asks);
        let c = Counts::of(&r);
        assert_eq!((c.ready, c.failed, c.asking, c.installable()), (2, 1, 1, 0));
    }

    #[test]
    fn search_and_filters_narrow_the_rows_and_the_caps_hold() {
        let d = doc();
        let r = rows(
            &d,
            &plan_of(["present", "skipped", "missing", "missing"]),
            &preview(&["three"]),
            &Overlay::default(),
        );
        assert!(matches(&r[0], "", Filter::All));
        assert!(
            matches(&r[0], "ONE", Filter::All),
            "the search ignores case"
        );
        assert!(!matches(&r[0], "two", Filter::All));
        assert!(Filter::Present.passes(&r[0]) && !Filter::Present.passes(&r[1]));
        assert!(Filter::Off.passes(&r[1]));
        assert!(Filter::Ready.passes(&r[2]));
        assert!(
            !Filter::ToDownload.passes(&r[1]),
            "an off mod needs no download"
        );
        let c = Counts::of(&r);
        assert_eq!(Filter::ToDownload.count(&c), 0);
        assert_eq!(Filter::ALL.map(Filter::label)[2], "To download");
        assert_eq!(shown(90, false, false, 0), GROUP_CAP);
        assert_eq!(shown(90, false, true, 0), 90);
        assert_eq!(shown(90, true, false, 100), FILTER_CAP - 100);
        assert_eq!(shown(5, true, false, FILTER_CAP + 5), 0);
    }

    #[test]
    fn the_next_pages_are_the_first_ten_downloads_that_have_a_page_and_are_not_waited_for() {
        let mut d = doc();
        d.mods.retain(|m| m.id != "four");
        for i in 0..12 {
            d.mods.push(ListMod {
                id: format!("n{i}"),
                name: format!("N{i}"),
                group: None,
                enabled: true,
                why_off: None,
                from: Where::Nexus,
                file: None,
                size: None,
                page: Some(format!(
                    "https://www.nexusmods.com/newvegas/mods/{i}?tab=files"
                )),
                note: None,
            });
        }
        let plan = Plan::default();
        let r = rows(&d, &plan, &Install::default(), &Overlay::default());
        let waiting = vec!["n0".to_owned()];
        let next = next_pages(&r, &waiting);
        assert_eq!(next.len(), OPEN_AT_ONCE);
        assert!(
            next.iter()
                .all(|p| p.item.id != "n0" && p.item.from != Where::ByHand)
        );
        assert!(openable("https://example.org") && !openable("file:///etc/passwd"));
    }

    #[test]
    fn the_install_answer_is_read_and_a_bad_one_is_refused() {
        let i = preview(&["a", "b"]);
        assert_eq!((i.steps.len(), i.profile.as_str()), (2, "Default"));
        assert!(parse_install("nothing").is_err());
        assert!(parse_install(r#"{"steps":[{"id":"a","result":"odd"}]}"#).is_err());
    }

    #[test]
    fn the_watch_answer_tells_what_was_found_and_what_was_refused() {
        let out = r#"{"found":[{"file":"one.7z","name":"One"}],
            "refused":[{"id":"three","file":"three.7z","why":"the size is 5 bytes where the list says 9"}],
            "imported":1,"wanted":3}"#;
        let w = parse_watch(out).unwrap();
        assert_eq!(w.found, vec![("one.7z".to_owned(), "One".to_owned())]);
        assert_eq!(w.refused.len(), 1);
        assert_eq!(w.refused[0].0, "three");
        assert!(
            w.refused[0].1.contains("three.7z") && w.refused[0].1.ends_with("It was not used.")
        );
        assert_eq!(w.wanted, Some(3));
        assert_eq!(parse_watch("{}").unwrap(), Watched::default());
        assert!(parse_watch("Nothing to wait for.").is_err());
    }

    #[test]
    fn the_commands_carry_the_list_the_instance_and_the_profile() {
        assert_eq!(
            list_command("/i").shown(),
            "raul modlist list --instance /i"
        );
        assert_eq!(
            show_command("beautiful").shown(),
            "raul modlist show beautiful"
        );
        assert_eq!(
            plan_command("beautiful", "/i", Some("Default")).shown(),
            "raul modlist plan beautiful --instance /i --profile Default"
        );
        assert_eq!(
            watch_command("beautiful", "/i", None).shown(),
            "raul modlist watch beautiful --instance /i --once"
        );
        assert!(install_command("beautiful", "/i", None).writes);
        assert!(!preview_command("beautiful", "/i", None).writes);
    }

    #[test]
    fn my_lists_are_read_after_the_bundled_ones_and_are_named_by_their_file() {
        let all = parse_lists(
            r#"{"lists":[{"id":"beautiful","name":"Beautiful","mods":3}],
                "own":[{"id":"mine","name":"Mine","mods":1,"path":"/i/lists/mine.toml"}]}"#,
        )
        .unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].arg(), "beautiful");
        assert_eq!(all[1].arg(), "/i/lists/mine.toml");
        assert_eq!(
            parse_lists(r#"{"lists":[]}"#).unwrap().len(),
            0,
            "an answer without My lists is fine"
        );
    }

    #[test]
    fn a_refused_file_is_read_with_its_kind_line_and_rules() {
        let syntax = parse_check(
            r#"{"ok":false,"kind":"syntax","line":7,"message":"expected `=`","problems":[]}"#,
        )
        .unwrap()
        .unwrap_err();
        assert_eq!((syntax.why, syntax.line), (Why::Syntax, Some(7)));
        assert_eq!(syntax.title(), "This is not a Mod list file");
        assert_eq!(syntax.detail(), "Line 7: Expected `=`.");
        let rules = parse_check(
            r#"{"ok":false,"kind":"rules","line":null,"message":"x","problems":["one","two"]}"#,
        )
        .unwrap()
        .unwrap_err();
        assert_eq!(rules.title(), "This list breaks 2 rules");
        assert_eq!(rules.problems, ["one", "two"]);
        for (kind, title) in [
            ("empty", "This file is empty"),
            ("too-big", "This file is too big"),
            ("too-many-mods", "This file is too big"),
            ("schema", "This list uses another format"),
            ("game", "This list is for another game"),
            ("unreadable", "This file could not be read"),
        ] {
            let r = parse_check(&format!(
                r#"{{"ok":false,"kind":"{kind}","message":"it is so","problems":[]}}"#
            ))
            .unwrap()
            .unwrap_err();
            assert_eq!(r.title(), title, "{kind}");
            assert_eq!(r.detail(), "It is so.");
        }
        assert!(parse_check(r#"{"ok":false,"kind":"odd"}"#).is_err());
        assert!(parse_check("nothing").is_err());
    }

    #[test]
    fn a_checked_file_is_read_as_the_list_it_holds() {
        let doc = format!(r#"{{"ok":true,"list":{LIST}}}"#);
        let list = parse_check(&doc).unwrap().unwrap();
        assert_eq!(list.name, "Synthetic");
    }

    #[test]
    fn the_answers_of_import_remove_and_export_are_read() {
        let ok = parse_import(
            r#"{"ok":true,"id":"mine-2","name":"Mine 2","mods":1,"path":"/p","replaced":false}"#,
        )
        .unwrap();
        assert_eq!(
            (ok.id.as_str(), ok.name.as_str(), ok.replaced),
            ("mine-2", "Mine 2", false)
        );
        assert_eq!(
            parse_import(r#"{"ok":false,"message":"already there"}"#).unwrap_err(),
            "already there"
        );
        assert_eq!(parse_removed(r#"{"ok":true,"id":"mine"}"#).unwrap(), "mine");
        assert_eq!(
            parse_removed(r#"{"ok":false,"message":"not yours"}"#).unwrap_err(),
            "not yours"
        );
        let e = parse_export(
            r#"{"id":"x","name":"X","mods":4,"by_hand":1,"path":"/o/x.toml","toml":null}"#,
        )
        .unwrap();
        assert_eq!((e.mods, e.by_hand, e.path.as_str()), (4, 1, "/o/x.toml"));
        assert!(parse_export(r#"{"name":"X","mods":4}"#).is_err());
    }

    #[test]
    fn the_new_commands_carry_what_they_need() {
        assert_eq!(
            check_command("/f.toml").shown(),
            "raul modlist check /f.toml"
        );
        assert_eq!(
            import_command("/f.toml", "/i", Dup::Replace).shown(),
            "raul modlist import /f.toml --instance /i --replace"
        );
        assert!(
            import_command("/f.toml", "/i", Dup::Both)
                .shown()
                .ends_with("--keep-both")
        );
        let plain = import_command("/f.toml", "/i", Dup::None).shown();
        assert!(!plain.contains("--replace") && !plain.contains("--keep-both"));
        assert!(import_command("/f.toml", "/i", Dup::None).writes);
        assert_eq!(
            remove_command("mine", "/i").shown(),
            "raul modlist remove mine --instance /i"
        );
        assert_eq!(
            export_command(
                "/i",
                Some("Default"),
                "My list",
                Made::Ttw,
                "/o/my-list.toml"
            )
            .shown(),
            "raul modlist export --instance /i --profile Default --id my-list --name 'My list' --target ttw -o /o/my-list.toml"
        );
        assert_eq!(slug_of("Mine & Yours!"), "mine-yours");
        assert_eq!(slug_of("???"), "my-list");
        assert_eq!(Made::Vanilla.word(), "vanilla");
    }
}
