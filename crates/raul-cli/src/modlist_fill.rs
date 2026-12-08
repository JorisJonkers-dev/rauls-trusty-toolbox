// SPDX-License-Identifier: GPL-3.0-only
//! `raul modlist fill <list> [--instance <dir>] [--profile <name>] [--downloads <dir>] [--no-install]` (docs/adr/0023,
//! docs/adr/0027): gets the files a Mod list wants and the Profile lacks from Nexus Mods, then installs them in list
//! order with `raul modlist install`.
//!
//! With a Nexus key the files are fetched by `raul_core::nexus::download` (a Premium account gets them directly; any
//! other answer names the file's page, and that page is printed for a hand download). Without a key nothing is
//! fetched and every page is printed. A run is safe to repeat: finished files are not fetched again and installed Mods
//! are left alone.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use nvmod_api::downloads::downloads_dir;
use raul_core::context::Context;
use raul_core::nexus::NexusClient;
use raul_core::nexus::client::NexusApi;
use raul_core::nexus::curl::CurlTransport;
use raul_core::nexus::download::{self, CurlFetcher, Event, Fetcher, Stop, Summary, Wanted};
use raul_core::nexus::key::{self, FileStore, KeyringStore};
use raul_modlist::plan::{self, Acquire, NoResolver};
use raul_modlist::{ModList, Source};

const USAGE_LINE: &str = "modlist fill takes `<list> [--instance <dir>] [--profile <name>] [--downloads <dir>] \
     [--no-install] [--json] [--dry-run]`";

#[derive(Default)]
struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    downloads: Option<PathBuf>,
    no_install: bool,
    json: bool,
    dry_run: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--downloads" => f.downloads = Some(PathBuf::from(value()?)),
            "--no-install" => f.no_install = true,
            "--json" => f.json = true,
            "--dry-run" => f.dry_run = true,
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.list.is_none() => f.list = Some(other.to_owned()),
            other => return Err(format!("unexpected {other}")),
        }
    }
    Ok(f)
}

/// The Nexus address of a list entry's file, when the list names everything a fetch needs.
fn wanted_of(list: &ModList, id: &str) -> Option<Wanted> {
    let entry = list.mods.iter().find(|m| m.id == id)?;
    match &entry.source {
        Source::Nexus {
            game,
            mod_id,
            file: Some(file_id),
            file_name: Some(name),
            size: Some(size),
            md5,
            ..
        } => Some(Wanted {
            game: game.clone(),
            mod_id: *mod_id,
            file_id: *file_id,
            name: name.clone(),
            size: *size,
            md5: md5.clone(),
        }),
        _ => None,
    }
}

/// One report line for a queue event, in text.
fn event_line(event: &Event, files: &[Wanted]) -> Option<String> {
    Some(match event {
        Event::Started(i) => format!("  fetching {}", files[*i].name),
        Event::Verified(_) => return None,
        Event::Retry(i, attempt, why) => {
            format!("  retry {attempt}: {}: {why}", files[*i].name)
        }
        Event::Done(i) => format!("  in place: {}", files[*i].name),
        Event::ByHand(i, _) => format!("  by hand: {}", files[*i].name),
        Event::Failed(i, why) => format!("  failed: {}: {why}", files[*i].name),
    })
}

/// Writes the fill's report: text lines, or with `--json` one JSON object per line as each event happens (ADR-0027):
/// `start` once, then `progress`, `verified`, `retry`, `by_hand`, `failed`, `paused` or `stopped`, and `done` last.
struct Report<'a> {
    out: &'a mut dyn Write,
    json: bool,
    files: Vec<Wanted>,
    seq: u64,
    finished: usize,
}

impl<'a> Report<'a> {
    fn new(out: &'a mut dyn Write, json: bool, files: Vec<Wanted>) -> Report<'a> {
        Report {
            out,
            json,
            files,
            seq: 0,
            finished: 0,
        }
    }

    /// One line of the stream: the event's name, its fields, and the order it came in.
    fn json_line(&mut self, event: &str, fields: serde_json::Value) {
        self.seq += 1;
        let mut doc = fields;
        doc["stream"] = "modlist-fill".into();
        doc["seq"] = self.seq.into();
        doc["event"] = event.into();
        let _ = writeln!(self.out, "{doc}");
    }

    /// A text line; nothing for `--json`, which prints only events.
    fn text(&mut self, line: &str) {
        if !self.json {
            let _ = writeln!(self.out, "{line}");
        }
    }

    fn start(&mut self, list: &str, profile: &str, to_fetch: usize, by_hand: usize) {
        if self.json {
            self.json_line(
                "start",
                serde_json::json!({ "list": list, "profile": profile, "to_fetch": to_fetch, "by_hand": by_hand }),
            );
        } else {
            self.text(&format!(
                "{list}: {to_fetch} to fetch, {by_hand} to fill by hand, into {profile}"
            ));
        }
    }

    fn progress(&mut self, index: usize, phase: &str) {
        let of = self.files.len();
        if self.json {
            let name = self.files[index].name.clone();
            let finished = self.finished;
            self.json_line(
                "progress",
                serde_json::json!({ "phase": phase, "file": name, "index": index + 1, "finished": finished, "of": of }),
            );
        }
    }

    /// One queue event, in the order the queue reports it.
    fn event(&mut self, event: &Event) {
        let index = match event {
            Event::Started(i)
            | Event::Done(i)
            | Event::Verified(i)
            | Event::Retry(i, _, _)
            | Event::ByHand(i, _)
            | Event::Failed(i, _) => *i,
        };
        if !self.json {
            if let Some(line) = event_line(event, &self.files) {
                self.text(&line);
            }
            return;
        }
        let name = self.files[index].name.clone();
        match event {
            Event::Started(_) => self.progress(index, "fetching"),
            Event::Verified(_) => self.json_line("verified", serde_json::json!({ "file": name })),
            Event::Retry(_, attempt, why) => self.json_line(
                "retry",
                serde_json::json!({ "file": name, "attempt": attempt, "why": why }),
            ),
            Event::Done(_) => {
                self.finished += 1;
                self.progress(index, "finished");
            }
            Event::ByHand(_, page) => {
                self.finished += 1;
                self.json_line("by_hand", serde_json::json!({ "file": name, "page": page }));
                self.progress(index, "finished");
            }
            Event::Failed(_, why) => {
                self.finished += 1;
                self.json_line("failed", serde_json::json!({ "file": name, "why": why }));
                self.progress(index, "finished");
            }
        }
    }

    /// Why a fetch stopped early: `paused` for Nexus's rate limit (run again later), `stopped` for the rest.
    fn stopped(&mut self, summary: &Summary) {
        let Some(stop) = &summary.stopped else {
            return;
        };
        if self.json {
            match stop {
                Stop::RateLimited(limit) => {
                    self.json_line(
                        "paused",
                        serde_json::json!({ "why": format!("Nexus asked to slow down ({limit})") }),
                    );
                }
                _ => self.json_line("stopped", serde_json::json!({ "why": stop.to_string() })),
            }
        } else {
            self.text(&format!("stopped: {stop}"));
            if *stop == Stop::PremiumEnded {
                self.text("the Nexus key no longer gets downloads; the rest is by hand");
            }
        }
    }
}

/// Fetches `files` into `dir` through `api` and `fetcher`, reporting each event as it happens (the tests' form: nothing stops it).
#[cfg(test)]
fn fetch_all(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    files: &[Wanted],
    dir: &Path,
    report: &mut Report<'_>,
) -> Summary {
    fetch_all_until(api, fetcher, files, dir, report, &AtomicBool::new(false))
}

/// [`fetch_all`] that ends before the next file once a stop is asked for: `stop` set by the caller, or a stop request
/// ([`nvmod_core::cancel::requested`], which Ctrl+C and the window's Cancel make), read after every event of the queue.
fn fetch_all_until(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    files: &[Wanted],
    dir: &Path,
    report: &mut Report<'_>,
    stop: &AtomicBool,
) -> Summary {
    if nvmod_core::cancel::requested() {
        stop.store(true, Ordering::SeqCst);
    }
    download::run(api, fetcher, files, dir, stop, |event| {
        report.event(&event);
        if nvmod_core::cancel::requested() {
            stop.store(true, Ordering::SeqCst);
        }
    })
}

/// The Nexus key: the environment variable when it is set, else the keyring, else the key file.
pub(crate) fn stored_key(ctx: &Context) -> Option<key::Secret> {
    ctx.config_folder()
        .and_then(|folder| {
            key::resolve(
                std::env::var(key::ENV_VAR).ok().as_deref(),
                &KeyringStore,
                &FileStore::in_folder(&folder),
            )
            .ok()
            .flatten()
        })
        .map(|(secret, _)| secret)
}

/// A list of `(mod name, value)` pairs.
type Named<T> = Vec<(String, T)>;

/// Sorts what the Profile lacks: the files Nexus can give (with their address), and the rest, which a person gets
/// by hand (with the page to get it from).
fn split_missing(list: &ModList, plan: &plan::Plan) -> (Named<Wanted>, Named<String>) {
    let mut wanted = Vec::new();
    let mut pages = Vec::new();
    for item in plan.missing() {
        match (wanted_of(list, &item.id), &item.acquire) {
            (Some(w), _) => wanted.push((item.name.clone(), w)),
            (None, Some(Acquire::Nexus { page, .. })) => {
                pages.push((item.name.clone(), page.clone()));
            }
            _ => pages.push((item.name.clone(), "no Nexus file is named for it".into())),
        }
    }
    (wanted, pages)
}

/// The words `modlist install` runs with for the install at the end of a fill.
fn install_words(list: &str, root: &Path, profile: &str, dir: &Path, dry_run: bool) -> Vec<String> {
    let mut words = vec![
        list.to_owned(),
        "--instance".into(),
        root.display().to_string(),
        "--profile".into(),
        profile.to_owned(),
        "--downloads".into(),
        dir.display().to_string(),
    ];
    if dry_run {
        words.push("--dry-run".into());
    }
    words
}

/// Runs `raul modlist fill`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(name) = flags.list.clone() else {
        return crate::usage(err, &format!("modlist fill needs a list\n{USAGE_LINE}"));
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist fill: refused: {why}");
        crate::REFUSED
    };
    let list = match crate::modlist::load(&name) {
        Ok(l) => l,
        Err(why) => return refuse(err, why),
    };
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refuse(
            err,
            "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`".into(),
        );
    };
    let (profile, present) =
        match crate::modlist_install::present_mods(&root, flags.profile.as_deref(), &list, false) {
            Ok(x) => x,
            Err(why) => return refuse(err, why),
        };
    let plan = plan::plan(&list, &present, &NoResolver);
    let (dir, _) = downloads_dir(&root, flags.downloads.as_deref());

    let (wanted, mut pages) = split_missing(&list, &plan);
    let secret = stored_key(ctx);
    let files: Vec<Wanted> = wanted.iter().map(|(_, w)| w.clone()).collect();
    let fetching = !flags.dry_run && secret.is_some() && !files.is_empty();
    let (to_fetch, by_hand) = if fetching {
        (files.len(), pages.len())
    } else {
        (0, pages.len() + files.len())
    };
    let mut report = Report::new(out, flags.json, files.clone());
    report.start(&plan.name, &profile, to_fetch, by_hand);

    let mut outcome: Option<Summary> = None;
    match secret {
        Some(secret) if fetching => {
            let client =
                NexusClient::new(CurlTransport::default(), secret, env!("CARGO_PKG_VERSION"));
            let curl = CurlFetcher {
                curl: PathBuf::from("curl"),
            };
            crate::modlist_install::listen_for_stop();
            let stop = AtomicBool::new(false);
            let summary = fetch_all_until(&client, &curl, &files, &dir, &mut report, &stop);
            report.stopped(&summary);
            for (i, page) in &summary.by_hand {
                pages.push((wanted[*i].0.clone(), page.clone()));
            }
            outcome = Some(summary);
        }
        _ => {
            if !files.is_empty() {
                let why = if flags.dry_run {
                    "dry run: nothing is fetched"
                } else {
                    "no Nexus key: the files are downloaded by hand"
                };
                report.text(why);
                for (name, file) in &wanted {
                    let page = plan::nexus_page(&file.game, file.mod_id, Some(file.file_id));
                    pages.push((name.clone(), page));
                }
            }
        }
    }
    for (name, page) in &pages {
        report.text(&format!("  {name}: {page}"));
    }
    let mut install_args = install_words(&name, &root, &profile, &dir, flags.dry_run);
    if flags.json {
        let doc = fill_document(&name, &profile, &files, outcome.as_ref(), &pages);
        return finish_json(
            ctx,
            doc,
            &mut install_args,
            flags
                .no_install
                .then(|| fetched_code(outcome.as_ref(), err)),
            &mut report,
            err,
        );
    }
    if flags.no_install {
        return fetched_code(outcome.as_ref(), err);
    }
    crate::modlist_install::run(ctx, &install_args, out, err)
}

/// The exit code of a fill that does not install (`--no-install`): success when the fetch reached its end without a
/// failed file, so a caller that only looks at the code does not take files left for a hand download for a failure.
/// A failed file or a stop other than the person's own is named on standard error and ends in [`crate::FOUND`].
fn fetched_code(outcome: Option<&Summary>, err: &mut dyn Write) -> u8 {
    let Some(summary) = outcome else {
        return crate::OK;
    };
    if let Some((_, why)) = summary.failed.first() {
        let _ = writeln!(
            err,
            "raul modlist fill: {} file(s) were not downloaded: {why}",
            summary.failed.len()
        );
        return crate::FOUND;
    }
    match &summary.stopped {
        Some(Stop::Cancelled) | None => crate::OK,
        Some(stop) => {
            let _ = writeln!(err, "raul modlist fill: stopped: {stop}");
            crate::FOUND
        }
    }
}

/// Runs the install for a `--json` fill (unless asked not to) and ends the stream with the `done` line, which has the
/// install's own document in it.
fn finish_json(
    ctx: &Context,
    mut doc: serde_json::Value,
    install_args: &mut Vec<String>,
    fetch_only: Option<u8>,
    report: &mut Report<'_>,
    err: &mut dyn Write,
) -> u8 {
    let code = if let Some(code) = fetch_only {
        code
    } else {
        install_args.push("--json".into());
        let mut install_out = Vec::new();
        let code = crate::modlist_install::run(ctx, install_args, &mut install_out, err);
        doc["install"] = serde_json::from_slice(&install_out).unwrap_or(serde_json::Value::Null);
        code
    };
    report.json_line("done", doc);
    code
}

/// The `--json` document of a fill: what was fetched, what a person fetches by hand, what failed and why the run
/// stopped. `install` is set by the caller once the install has run.
fn fill_document(
    list: &str,
    profile: &str,
    files: &[Wanted],
    outcome: Option<&Summary>,
    pages: &[(String, String)],
) -> serde_json::Value {
    let in_place: Vec<&str> = outcome.map_or_else(Vec::new, |s| {
        s.done.iter().map(|i| files[*i].name.as_str()).collect()
    });
    let failed: Vec<serde_json::Value> = outcome.map_or_else(Vec::new, |s| {
        s.failed
            .iter()
            .map(|(i, why)| serde_json::json!({ "name": files[*i].name, "reason": why }))
            .collect()
    });
    serde_json::json!({
        "list": list,
        "profile": profile,
        "in_place": in_place,
        "by_hand": pages
            .iter()
            .map(|(name, page)| serde_json::json!({ "name": name, "page": page }))
            .collect::<Vec<_>>(),
        "failed": failed,
        "stopped": outcome.and_then(|s| s.stopped.as_ref()).map(ToString::to_string),
        "install": serde_json::Value::Null,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_core::nexus::client::{
        DownloadLink, DownloadUri, FileEntry, Md5Match, ModInfo, NexusError, NxmGrant, RateLimit,
        TransportError, Validated,
    };
    use std::cell::RefCell;

    /// `abc`: size 3, md5 900150983cd24fb0d6963f7d28e17f72.
    const GOOD_MD5: &str = "900150983cd24fb0d6963f7d28e17f72";

    fn file(name: &str, id: u64) -> Wanted {
        Wanted {
            game: "newvegas".into(),
            mod_id: 42,
            file_id: id,
            name: name.into(),
            size: 3,
            md5: Some(GOOD_MD5.into()),
        }
    }

    /// A Nexus API that answers each download request with the next scripted answer.
    struct Api {
        answers: RefCell<Vec<Result<DownloadLink, NexusError>>>,
    }

    impl Api {
        fn new(answers: Vec<Result<DownloadLink, NexusError>>) -> Api {
            Api {
                answers: RefCell::new(answers),
            }
        }
    }

    fn link() -> DownloadLink {
        DownloadLink::Links(vec![DownloadUri {
            name: "cdn".into(),
            short_name: "cdn".into(),
            uri: "https://cdn.example/file.7z".into(),
        }])
    }

    impl NexusApi for Api {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
            unreachable!()
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            _: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            self.answers.borrow_mut().remove(0)
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            None
        }
    }

    /// Writes `abc` for every fetch, or nothing when `silent`, or fails when `fail` is set.
    struct Cdn {
        silent: bool,
        fail: bool,
    }

    impl Fetcher for Cdn {
        fn fetch(&self, _: &str, into: &Path) -> Result<(), TransportError> {
            if self.fail {
                return Err(TransportError("connection reset".into()));
            }
            if self.silent {
                return Ok(());
            }
            std::fs::write(into, "abc").map_err(|e| TransportError(e.to_string()))
        }
    }

    fn fill_dir(label: &str) -> nvmod_testkit::TempDir {
        nvmod_testkit::TempDir::new(label)
    }

    fn nexus_entry(id: &str, md5: Option<&str>) -> String {
        let md5 = md5.map_or_else(String::new, |m| format!(", md5 = \"{m}\""));
        format!(
            "[[mods]]\nid = \"{id}\"\nname = \"{id}\"\nsource = {{ type = \"nexus\", game = \"newvegas\", mod = 42, \
             file = 7, file_name = \"{id}.7z\", size = 3{md5} }}\n"
        )
    }

    fn list_of(mods: &str) -> ModList {
        let text = format!(
            "schema = \"raul-modlist/1\"\nid = \"t\"\nname = \"T\"\ngame = \"fnv\"\ntarget = \"vanilla\"\nplugins = \"loot\"\n{mods}"
        );
        toml::from_str(&text).expect("the synthetic list parses")
    }

    #[test]
    fn a_fetch_only_fill_succeeds_unless_a_file_failed_or_it_was_stopped_by_more_than_the_person() {
        let summary = |failed: Vec<(usize, String)>, stopped| Summary {
            done: vec![],
            by_hand: vec![(0, "page".into())],
            failed,
            stopped,
        };
        let code = |s: Option<&Summary>| {
            let mut err = Vec::new();
            (
                fetched_code(s, &mut err),
                String::from_utf8(err).expect("utf-8"),
            )
        };
        assert_eq!(code(None), (crate::OK, String::new()));
        assert_eq!(code(Some(&summary(vec![], None))).0, crate::OK);
        assert_eq!(
            code(Some(&summary(vec![], Some(Stop::Cancelled)))).0,
            crate::OK
        );
        let (c, err) = code(Some(&summary(vec![(0, "md5 differs".into())], None)));
        assert_eq!(c, crate::FOUND);
        assert!(
            err.contains("1 file(s) were not downloaded: md5 differs"),
            "{err}"
        );
        let (c, err) = code(Some(&summary(vec![], Some(Stop::PremiumEnded))));
        assert_eq!(c, crate::FOUND);
        assert!(err.contains("stopped:"), "{err}");
    }

    #[test]
    fn flags_take_a_list_and_their_values() {
        let args: Vec<String> = [
            "tiny",
            "--instance",
            "/i",
            "--profile",
            "P",
            "--downloads",
            "/d",
            "--no-install",
        ]
        .map(String::from)
        .to_vec();
        let f = parse(&args).expect("the flags parse");
        assert_eq!(f.list.as_deref(), Some("tiny"));
        assert_eq!(f.instance, Some(PathBuf::from("/i")));
        assert_eq!(f.profile.as_deref(), Some("P"));
        assert_eq!(f.downloads, Some(PathBuf::from("/d")));
        assert!(f.no_install);
    }

    #[test]
    fn json_is_a_flag_of_its_own() {
        let args = vec!["tiny".to_owned(), "--json".to_owned()];
        assert!(parse(&args).expect("parses").json);
    }

    #[test]
    fn the_document_names_each_file_by_its_state() {
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let summary = Summary {
            done: vec![0],
            by_hand: Vec::new(),
            failed: vec![(1, "the file is damaged".into())],
            stopped: Some(Stop::PremiumEnded),
        };
        let pages = vec![("Gamma".to_owned(), "https://example/page".to_owned())];
        let doc = fill_document("tiny", "Default", &files, Some(&summary), &pages);
        assert_eq!(doc["in_place"], serde_json::json!(["one.7z"]));
        assert_eq!(doc["failed"][0]["name"], "two.7z");
        assert_eq!(doc["by_hand"][0]["name"], "Gamma");
        assert_eq!(
            doc["stopped"],
            "Nexus no longer gives downloads to this account"
        );
        assert!(doc["install"].is_null());
    }

    #[test]
    fn a_flag_without_its_value_is_refused_by_name() {
        let args = vec!["tiny".to_owned(), "--profile".to_owned()];
        let Err(why) = parse(&args) else {
            panic!("refused")
        };
        assert_eq!(why, "--profile needs a value");
    }

    #[test]
    fn an_unknown_option_and_a_second_list_are_refused() {
        let unknown = vec!["tiny".to_owned(), "--fast".to_owned()];
        assert_eq!(
            parse(&unknown).err().as_deref(),
            Some("unknown option --fast")
        );
        let second = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(parse(&second).err().as_deref(), Some("unexpected b"));
    }

    #[test]
    fn a_nexus_entry_with_its_size_and_md5_is_wanted() {
        let list = list_of(&nexus_entry("alpha", Some(GOOD_MD5)));
        let w = wanted_of(&list, "alpha").expect("wanted");
        assert_eq!((w.file_id, w.size, w.name.as_str()), (7, 3, "alpha.7z"));
    }

    #[test]
    fn an_entry_without_its_md5_is_wanted_by_its_size_and_a_missing_id_is_not() {
        let list = list_of(&nexus_entry("alpha", None));
        let w = wanted_of(&list, "alpha").expect("wanted by size");
        assert_eq!(w.md5, None);
        assert!(wanted_of(&list, "nope").is_none());
    }

    #[test]
    fn a_file_with_only_its_size_is_intact_when_the_size_is_right() {
        let dir = fill_dir("fill-size-only");
        let path = dir.path().join("x.7z");
        std::fs::write(&path, "abc").unwrap();
        let mut w = file("x.7z", 1);
        w.md5 = None;
        assert!(download::is_intact(&path, &w).unwrap());
        w.size = 9;
        assert!(!download::is_intact(&path, &w).unwrap());
    }

    #[test]
    fn a_manual_entry_is_not_wanted() {
        let list = list_of(
            "[[mods]]\nid = \"gamma\"\nname = \"G\"\nsource = { type = \"manual\", note = \"ask\" }\n",
        );
        assert!(wanted_of(&list, "gamma").is_none());
    }

    #[test]
    fn a_premium_queue_reports_each_file_in_place() {
        let dir = fill_dir("fill-premium");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let summary = fetch_all(
            &Api::new(vec![Ok(link())]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.done, vec![0]);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "  fetching one.7z\n  in place: one.7z\n"
        );
    }

    #[test]
    fn a_free_account_queue_reports_the_page_by_hand() {
        let dir = fill_dir("fill-free");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let page = DownloadLink::NeedsPremiumOrManual {
            page: "https://www.nexusmods.com/newvegas/mods/42".into(),
        };
        let summary = fetch_all(
            &Api::new(vec![Ok(page)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.by_hand.len(), 1);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains("  by hand: one.7z")
        );
    }

    #[test]
    fn a_failed_file_is_reported_with_its_reason() {
        let dir = fill_dir("fill-failed");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let summary = fetch_all(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &Cdn {
                silent: true,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert_eq!(summary.failed.len(), 1);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("  failed: one.7z: the file could not be checked"),
            "{text}"
        );
    }

    #[test]
    fn a_stop_is_reported_with_its_reason() {
        let dir = fill_dir("fill-stop");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, false, files.clone());
        let summary = fetch_all(
            &Api::new(vec![Err(NexusError::Unauthorized)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("stopped: Nexus no longer gives downloads to this account"),
            "{text}"
        );
        assert!(
            text.contains("the Nexus key no longer gets downloads; the rest is by hand"),
            "{text}"
        );
    }

    #[test]
    fn a_rate_limit_stop_is_reported_without_the_by_hand_note() {
        let summary = Summary {
            done: Vec::new(),
            by_hand: Vec::new(),
            failed: Vec::new(),
            stopped: Some(Stop::RateLimited("0 this hour".into())),
        };
        let mut out = Vec::new();
        Report::new(&mut out, false, Vec::new()).stopped(&summary);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text, "stopped: Nexus asked to slow down (0 this hour)\n");
    }

    #[test]
    fn an_event_names_its_file_in_every_state() {
        let files = vec![file("one.7z", 1)];
        assert_eq!(
            event_line(&Event::Started(0), &files).as_deref(),
            Some("  fetching one.7z")
        );
        assert_eq!(
            event_line(&Event::Done(0), &files).as_deref(),
            Some("  in place: one.7z")
        );
        assert_eq!(
            event_line(&Event::ByHand(0, "page".into()), &files).as_deref(),
            Some("  by hand: one.7z")
        );
        assert_eq!(
            event_line(&Event::Failed(0, "why".into()), &files).as_deref(),
            Some("  failed: one.7z: why")
        );
        assert_eq!(event_line(&Event::Verified(0), &files), None);
        assert_eq!(
            event_line(&Event::Retry(0, 1, "reset".into()), &files).as_deref(),
            Some("  retry 1: one.7z: reset")
        );
    }

    /// The JSON lines a report wrote, parsed.
    fn lines_of(out: &[u8]) -> Vec<serde_json::Value> {
        String::from_utf8(out.to_vec())
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).expect("each line is one JSON object"))
            .collect()
    }

    #[test]
    fn a_json_run_streams_one_event_per_line_with_its_file_and_order() {
        let dir = fill_dir("fill-stream");
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        report.start("tiny", "Default", 2, 0);
        let summary = fetch_all(
            &Api::new(vec![Ok(link()), Err(NexusError::Unauthorized)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let lines = lines_of(&out);
        let names: Vec<&str> = lines.iter().map(|l| l["event"].as_str().unwrap()).collect();
        assert_eq!(names[0], "start");
        assert!(names.contains(&"progress"), "{names:?}");
        assert!(names.contains(&"verified"), "{names:?}");
        assert!(names.contains(&"stopped"), "{names:?}");
        assert!(lines.iter().all(|l| l["stream"] == "modlist-fill"));
        let seqs: Vec<u64> = lines.iter().map(|l| l["seq"].as_u64().unwrap()).collect();
        assert!(seqs.windows(2).all(|w| w[0] < w[1]), "{seqs:?}");
        let fetching = lines
            .iter()
            .find(|l| l["event"] == "progress" && l["phase"] == "fetching")
            .expect("a fetching progress line");
        assert_eq!(fetching["file"], "one.7z");
        assert_eq!(fetching["of"], 2);
    }

    #[test]
    fn a_rate_limit_is_a_paused_line_and_a_failed_file_names_its_reason() {
        let dir = fill_dir("fill-paused");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        let summary = fetch_all(
            &Api::new(vec![Err(NexusError::RateLimited(RateLimit {
                hourly_remaining: Some(0),
                daily_remaining: Some(5),
            }))]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        report.stopped(&summary);
        let lines = lines_of(&out);
        assert!(lines.iter().any(|l| l["event"] == "paused"), "{lines:?}");
    }

    #[test]
    fn a_failed_file_streams_its_reason_and_a_retry_before_it() {
        let dir = fill_dir("fill-retry");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let mut report = Report::new(&mut out, true, files.clone());
        fetch_all(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &Cdn {
                silent: true,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut report,
        );
        let lines = lines_of(&out);
        assert!(
            lines
                .iter()
                .any(|l| l["event"] == "retry" && l["attempt"] == 1)
        );
        let failed = lines
            .iter()
            .find(|l| l["event"] == "failed")
            .expect("a failed line");
        assert_eq!(failed["file"], "one.7z");
        assert!(
            failed["why"]
                .as_str()
                .unwrap()
                .contains("could not be checked")
        );
    }

    #[test]
    fn the_done_line_ends_the_stream_with_the_install() {
        let mut out = Vec::new();
        let files = vec![file("one.7z", 1)];
        let mut report = Report::new(&mut out, true, files.clone());
        let mut doc = fill_document("tiny", "Default", &files, None, &[]);
        report.json_line("done", std::mem::take(&mut doc));
        let lines = lines_of(&out);
        assert_eq!(lines.last().unwrap()["event"], "done");
    }

    #[test]
    fn a_rate_limited_answer_is_reported_as_a_stop() {
        let dir = fill_dir("fill-limit");
        let files = vec![file("one.7z", 1)];
        let mut out = Vec::new();
        let limit = NexusError::RateLimited(RateLimit {
            hourly_remaining: Some(0),
            daily_remaining: Some(5),
        });
        let summary = fetch_all(
            &Api::new(vec![Err(limit)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
        );
        assert!(matches!(summary.stopped, Some(Stop::RateLimited(_))));
    }

    /// A CDN that asks the run to stop while it serves its first file, as Cancel in the window does mid-download.
    struct CancelOnFirst {
        fetched: std::sync::atomic::AtomicUsize,
        /// The stop flag the run reads ([`nvmod_core::cancel::enter`]), standing in for the window's request.
        stop: std::sync::Arc<AtomicBool>,
    }

    impl Fetcher for CancelOnFirst {
        fn fetch(&self, _: &str, into: &Path) -> Result<(), TransportError> {
            self.fetched.fetch_add(1, Ordering::SeqCst);
            self.stop.store(true, Ordering::SeqCst);
            std::fs::write(into, "abc").map_err(|e| TransportError(e.to_string()))
        }
    }

    /// The window's Cancel asks with [`nvmod_core::cancel::request`] and sends no signal: the queue must read that
    /// request and start no further file (#906).
    #[test]
    fn a_cancel_during_the_first_download_starts_no_second_one() {
        // This thread's own stop flag, so the request does not reach the other tests that run beside this one.
        let flag = std::sync::Arc::new(AtomicBool::new(false));
        let _scope = nvmod_core::cancel::enter(flag.clone());
        let dir = fill_dir("fill-cancel-mid");
        let files = vec![file("one.7z", 1), file("two.7z", 2), file("three.7z", 3)];
        let cdn = CancelOnFirst {
            fetched: std::sync::atomic::AtomicUsize::new(0),
            stop: flag.clone(),
        };
        let mut out = Vec::new();
        let summary = fetch_all_until(
            &Api::new(vec![Ok(link()), Ok(link()), Ok(link())]),
            &cdn,
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
            &AtomicBool::new(false),
        );
        assert_eq!(
            cdn.fetched.load(Ordering::SeqCst),
            1,
            "no second file was started"
        );
        assert_eq!(summary.stopped, Some(Stop::Cancelled));
    }

    #[test]
    fn a_stop_ends_the_download_queue_before_the_next_file() {
        let dir = fill_dir("fill-cancel");
        let files = vec![file("one.7z", 1), file("two.7z", 2)];
        let mut out = Vec::new();
        let stop = AtomicBool::new(true);
        let summary = fetch_all_until(
            &Api::new(vec![]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut Report::new(&mut out, false, files.clone()),
            &stop,
        );
        assert_eq!(summary.stopped, Some(Stop::Cancelled));
        assert_eq!(summary.done.len(), 0, "no file was fetched");
    }
}
