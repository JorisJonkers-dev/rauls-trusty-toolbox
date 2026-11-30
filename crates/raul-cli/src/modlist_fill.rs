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
use std::sync::atomic::AtomicBool;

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
            md5: Some(md5),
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

/// One report line for a queue event.
fn event_line(event: &Event, files: &[Wanted]) -> String {
    match event {
        Event::Started(i) => format!("  fetching {}", files[*i].name),
        Event::Done(i) => format!("  in place: {}", files[*i].name),
        Event::ByHand(i, _) => format!("  by hand: {}", files[*i].name),
        Event::Failed(i, why) => format!("  failed: {}: {why}", files[*i].name),
    }
}

/// Fetches `files` into `dir` through `api` and `fetcher`, one report line per event.
fn fetch_all(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    files: &[Wanted],
    dir: &Path,
    out: &mut dyn Write,
) -> Summary {
    let stop = AtomicBool::new(false);
    download::run(api, fetcher, files, dir, &stop, |event| {
        let _ = writeln!(out, "{}", event_line(&event, files));
    })
}

/// The lines after a fetch that stopped early.
fn report_stop(out: &mut dyn Write, summary: &Summary) {
    if let Some(stop) = &summary.stopped {
        let _ = writeln!(out, "stopped: {stop}");
        if *stop == Stop::PremiumEnded {
            let _ = writeln!(
                out,
                "the Nexus key no longer gets downloads; the rest is by hand"
            );
        }
    }
}

/// The Nexus key: the environment variable when it is set, else the keyring, else the key file.
fn stored_key(ctx: &Context) -> Option<key::Secret> {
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
    // With --json the text lines are not written: one document is printed at the end.
    let mut silent = std::io::sink();
    let text: &mut dyn Write = if flags.json { &mut silent } else { &mut *out };
    let _ = writeln!(
        text,
        "{}: {to_fetch} to fetch, {by_hand} to fill by hand, into {profile}",
        plan.name,
    );

    let mut outcome: Option<Summary> = None;
    match secret {
        Some(secret) if fetching => {
            let client =
                NexusClient::new(CurlTransport::default(), secret, env!("CARGO_PKG_VERSION"));
            let curl = CurlFetcher {
                curl: PathBuf::from("curl"),
            };
            let summary = fetch_all(&client, &curl, &files, &dir, text);
            report_stop(text, &summary);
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
                let _ = writeln!(text, "{why}");
                for (name, file) in &wanted {
                    let page = plan::nexus_page(&file.game, file.mod_id, Some(file.file_id));
                    pages.push((name.clone(), page));
                }
            }
        }
    }
    for (name, page) in &pages {
        let _ = writeln!(text, "  {name}: {page}");
    }
    let mut install_args = install_words(&name, &root, &profile, &dir, flags.dry_run);
    if flags.json {
        let doc = fill_document(&name, &profile, &files, outcome.as_ref(), &pages);
        return finish_json(ctx, doc, &mut install_args, flags.no_install, out, err);
    }
    if flags.no_install {
        return crate::FOUND;
    }
    crate::modlist_install::run(ctx, &install_args, out, err)
}

/// Runs the install for a `--json` fill (unless asked not to) and prints the document with the install's own
/// document in it.
fn finish_json(
    ctx: &Context,
    mut doc: serde_json::Value,
    install_args: &mut Vec<String>,
    no_install: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    if no_install {
        let _ = writeln!(out, "{doc}");
        return crate::FOUND;
    }
    install_args.push("--json".into());
    let mut install_out = Vec::new();
    let code = crate::modlist_install::run(ctx, install_args, &mut install_out, err);
    doc["install"] = serde_json::from_slice(&install_out).unwrap_or(serde_json::Value::Null);
    let _ = writeln!(out, "{doc}");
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
            md5: GOOD_MD5.into(),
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
    fn an_entry_without_its_md5_is_not_wanted_and_a_missing_id_is_not_either() {
        let list = list_of(&nexus_entry("alpha", None));
        assert!(wanted_of(&list, "alpha").is_none());
        assert!(wanted_of(&list, "nope").is_none());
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
            &mut out,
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
            &mut out,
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
            &mut out,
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
        let summary = fetch_all(
            &Api::new(vec![Err(NexusError::Unauthorized)]),
            &Cdn {
                silent: false,
                fail: false,
            },
            &files,
            &dir.path().join("dl"),
            &mut out,
        );
        report_stop(&mut out, &summary);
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
        report_stop(&mut out, &summary);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text, "stopped: Nexus asked to slow down (0 this hour)\n");
    }

    #[test]
    fn an_event_names_its_file_in_every_state() {
        let files = vec![file("one.7z", 1)];
        assert_eq!(event_line(&Event::Started(0), &files), "  fetching one.7z");
        assert_eq!(event_line(&Event::Done(0), &files), "  in place: one.7z");
        assert_eq!(
            event_line(&Event::ByHand(0, "page".into()), &files),
            "  by hand: one.7z"
        );
        assert_eq!(
            event_line(&Event::Failed(0, "why".into()), &files),
            "  failed: one.7z: why"
        );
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
            &mut out,
        );
        assert!(matches!(summary.stopped, Some(Stop::RateLimited(_))));
    }
}
