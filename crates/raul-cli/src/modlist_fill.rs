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
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use nvmod_api::downloads::downloads_dir;
use raul_core::context::Context;
use raul_core::nexus::curl::CurlTransport;
use raul_core::nexus::download::{self, CurlFetcher, Event, Stop, Wanted};
use raul_core::nexus::key::{self, FileStore, KeyringStore};
use raul_core::nexus::NexusClient;
use raul_modlist::plan::{self, Acquire, NoResolver};
use raul_modlist::{ModList, Source};

const USAGE_LINE: &str = "modlist fill takes `<list> [--instance <dir>] [--profile <name>] [--downloads <dir>] \
     [--no-install]`";

#[derive(Default)]
struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    downloads: Option<PathBuf>,
    no_install: bool,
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
        match crate::modlist_install::present_mods(&root, flags.profile.as_deref()) {
            Ok(x) => x,
            Err(why) => return refuse(err, why),
        };
    let plan = plan::plan(&list, &present, &NoResolver);
    let (dir, _) = downloads_dir(&root, flags.downloads.as_deref());

    let mut wanted = Vec::new();
    let mut pages = Vec::new();
    for item in plan.missing() {
        match (wanted_of(&list, &item.id), &item.acquire) {
            (Some(w), _) => wanted.push((item.name.clone(), w)),
            (None, Some(Acquire::Nexus { page, .. })) => pages.push((item.name.clone(), page.clone())),
            _ => pages.push((item.name.clone(), "no Nexus file is named for it".into())),
        }
    }
    let _ = writeln!(
        out,
        "{}: {} to fetch, {} to fill by hand, into {profile}",
        plan.name,
        wanted.len(),
        pages.len()
    );

    let secret = ctx
        .config_folder()
        .and_then(|folder| {
            key::resolve(
                std::env::var(key::ENV_VAR).ok().as_deref(),
                &KeyringStore,
                &FileStore::in_folder(&folder),
            )
            .ok()
            .flatten()
        })
        .map(|(secret, _)| secret);
    match secret {
        Some(secret) if !wanted.is_empty() => {
            let client = NexusClient::new(CurlTransport::default(), secret, env!("CARGO_PKG_VERSION"));
            let files: Vec<Wanted> = wanted.iter().map(|(_, w)| w.clone()).collect();
            let stop = AtomicBool::new(false);
            let summary = download::run(&client, &CurlFetcher { curl: PathBuf::from("curl") }, &files, &dir, &stop, |e| {
                let line = match e {
                    Event::Started(i) => format!("  fetching {}", files[i].name),
                    Event::Done(i) => format!("  in place: {}", files[i].name),
                    Event::ByHand(i, page) => {
                        pages.push((files[i].name.clone(), page));
                        format!("  by hand: {}", files[i].name)
                    }
                    Event::Failed(i, why) => format!("  failed: {}: {why}", files[i].name),
                };
                let _ = writeln!(out, "{line}");
            });
            if let Some(stop) = &summary.stopped {
                let _ = writeln!(out, "stopped: {stop}");
                if *stop == Stop::PremiumEnded {
                    let _ = writeln!(out, "the Nexus key no longer gets downloads; the rest is by hand");
                }
            }
            for (i, why) in summary.failed {
                let _ = writeln!(out, "failed: {}: {why}", files[i].name);
            }
        }
        _ => {
            if !wanted.is_empty() {
                let _ = writeln!(out, "no Nexus key: the files are downloaded by hand");
                pages.extend(wanted.iter().map(|(n, w)| {
                    (
                        n.clone(),
                        raul_modlist::plan::nexus_page(&w.game, w.mod_id, Some(w.file_id)),
                    )
                }));
            }
        }
    }
    for (name, page) in &pages {
        let _ = writeln!(out, "  {name}: {page}");
    }
    if flags.no_install {
        return crate::FOUND;
    }
    let install = [
        name,
        "--instance".into(),
        root.display().to_string(),
        "--profile".into(),
        profile,
        "--downloads".into(),
        dir.display().to_string(),
    ];
    crate::modlist_install::run(ctx, &install, out, err)
}
