// SPDX-License-Identifier: GPL-3.0-only
//! `raul modlist check|import|remove` and the lists of "My lists" (ADR-0023, #690): a Mod list file somebody hands over
//! is checked against the limits and the rules of the format, kept as one file of the Instance's `lists` folder, and
//! listed next to the bundled ones. Only `import` and `remove` write, and only in that folder.

use std::io::Write;
use std::path::{Path, PathBuf};

use raul_core::context::Context;
use raul_modlist::check::{Refusal, check};
use raul_modlist::{BUNDLED_IDS, ModList, bundled};
use serde_json::json;

use crate::modlist::{Flags, instance_root};

const USAGE_LINE: &str = "modlist check takes `<file> [--json]`, import `<file> --instance <dir> [--replace|--keep-both] \
     [--json]` and remove `<id> --instance <dir> [--json]`";
/// The folder of the Instance that holds the Mod lists a person imported.
const LISTS_FOLDER: &str = "lists";

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // one switch per command-line flag
struct Own {
    replace: bool,
    keep_both: bool,
}

/// The folder of "My lists" in an Instance.
pub(crate) fn own_dir(root: &Path) -> PathBuf {
    root.join(LISTS_FOLDER)
}

/// The lists of "My lists" that read and pass the check, in the order of their file names, with their files. A file that
/// does not pass is left out: it is not a list.
pub(crate) fn own_lists(root: &Path) -> Vec<(ModList, PathBuf)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(own_dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|p| check(&std::fs::read(&p).ok()?).ok().map(|l| (l, p)))
        .collect()
}

fn parse(args: &[String]) -> Result<(Flags, Own), String> {
    let mut own = Own::default();
    let mut rest: Vec<String> = Vec::new();
    for a in args {
        match a.as_str() {
            "--replace" => own.replace = true,
            "--keep-both" => own.keep_both = true,
            other => rest.push(other.to_owned()),
        }
    }
    if own.replace && own.keep_both {
        return Err("--replace and --keep-both exclude each other".to_owned());
    }
    let flags = crate::modlist::parse_flags(&rest)?;
    Ok((flags, own))
}

/// `raul modlist check|import|remove ...`; `verb` is which, `args` what follows it.
pub(crate) fn run(
    ctx: &Context,
    verb: &str,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let (flags, own) = match parse(args) {
        Ok(x) => x,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(target) = flags.list.clone() else {
        return crate::usage(
            err,
            &format!("modlist {verb} needs a file or an id\n{USAGE_LINE}"),
        );
    };
    let say = |out: &mut dyn Write, err: &mut dyn Write, doc: &serde_json::Value, text: &str| {
        let shown = if flags.json {
            format!(
                "{}\n",
                serde_json::to_string_pretty(doc).unwrap_or_default()
            )
        } else {
            format!("{text}\n")
        };
        crate::write_or_fail(out, err, &shown)
    };
    let refuse = |out: &mut dyn Write, err: &mut dyn Write, doc: &serde_json::Value, why: &str| {
        let _ = writeln!(err, "raul modlist {verb}: refused: {why}");
        if flags.json {
            let _ = writeln!(
                out,
                "{}",
                serde_json::to_string_pretty(doc).unwrap_or_default()
            );
        }
        crate::REFUSED
    };
    if verb == "remove" {
        return remove(ctx, &flags, &target, out, err, &say, &refuse);
    }
    let bytes = match std::fs::read(&target) {
        Ok(b) => b,
        Err(e) => {
            let doc = json!({ "ok": false, "kind": "unreadable", "line": null,
                "message": format!("could not read {target}: {e}"), "problems": [] });
            return refuse(out, err, &doc, &format!("could not read {target}: {e}"));
        }
    };
    let list = match check(&bytes) {
        Ok(l) => l,
        Err(r) => return refuse(out, err, &refusal_doc(&r), &refusal_text(&r)),
    };
    if verb == "check" {
        let doc = json!({ "ok": true, "list": list });
        let text = format!("{}: {} Mods, passes the check", list.name, list.mods.len());
        return say(out, err, &doc, &text);
    }
    import(ctx, &flags, &own, (list, &bytes), out, err, &say, &refuse)
}

fn refusal_doc(r: &Refusal) -> serde_json::Value {
    let mut doc = serde_json::to_value(r).unwrap_or_default();
    doc["ok"] = json!(false);
    doc
}

fn refusal_text(r: &Refusal) -> String {
    let mut s = r.message.clone();
    if let Some(line) = r.line {
        s = format!("line {line}: {s}");
    }
    for p in &r.problems {
        s.push_str("\n  ");
        s.push_str(p);
    }
    s
}

type Say<'a> = dyn Fn(&mut dyn Write, &mut dyn Write, &serde_json::Value, &str) -> u8 + 'a;
type Refuse<'a> = dyn Fn(&mut dyn Write, &mut dyn Write, &serde_json::Value, &str) -> u8 + 'a;

#[allow(clippy::too_many_arguments)] // the command's own pieces, passed along
fn import(
    ctx: &Context,
    flags: &Flags,
    own: &Own,
    (mut list, bytes): (ModList, &[u8]),
    out: &mut dyn Write,
    err: &mut dyn Write,
    say: &Say<'_>,
    refuse: &Refuse<'_>,
) -> u8 {
    let no = |why: String| json!({ "ok": false, "kind": "refused", "line": null, "message": why, "problems": [] });
    let root = match instance_root(ctx, flags) {
        Ok(r) => r,
        Err(why) => return refuse(out, err, &no(why.clone()), &why),
    };
    let existing = own_lists(&root);
    let bundled_hit = BUNDLED_IDS
        .iter()
        .filter_map(|id| bundled(id)?.ok())
        .find(|b| b.id == list.id || b.name.eq_ignore_ascii_case(&list.name));
    let own_hit = existing
        .iter()
        .find(|(l, _)| l.id == list.id || l.name.eq_ignore_ascii_case(&list.name));
    let mut replaced = false;
    let mut changed = false;
    if bundled_hit.is_some() || own_hit.is_some() {
        if own.keep_both {
            let taken_id =
                |id: &str| BUNDLED_IDS.contains(&id) || existing.iter().any(|(l, _)| l.id == id);
            let taken_name = |n: &str| {
                BUNDLED_IDS
                    .iter()
                    .filter_map(|id| bundled(id)?.ok())
                    .any(|b| b.name.eq_ignore_ascii_case(n))
                    || existing.iter().any(|(l, _)| l.name.eq_ignore_ascii_case(n))
            };
            let mut n = 2;
            while taken_id(&format!("{}-{n}", list.id)) || taken_name(&format!("{} {n}", list.name))
            {
                n += 1;
            }
            list.id = format!("{}-{n}", list.id);
            list.name = format!("{} {n}", list.name);
            changed = true;
        } else if own.replace && bundled_hit.is_none() {
            replaced = true;
        } else {
            let why = if bundled_hit.is_some() {
                format!(
                    "`{}` is already a list raul carries; pass --keep-both to keep yours next to it",
                    list.name
                )
            } else {
                format!(
                    "`{}` is already in My lists; pass --replace or --keep-both",
                    list.name
                )
            };
            return refuse(out, err, &no(why.clone()), &why);
        }
    }
    let dir = own_dir(&root);
    let path = dir.join(format!("{}.toml", list.id));
    // A list that is replaced may sit in a file of another name: that file goes, the new one is written.
    let old = own_hit.map(|(_, p)| p.clone()).filter(|_| replaced);
    let text = if changed {
        match list.to_toml() {
            Ok(t) => t.into_bytes(),
            Err(why) => return refuse(out, err, &no(why.clone()), &why),
        }
    } else {
        bytes.to_vec()
    };
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(&dir)?;
        let part = dir.join(format!("{}.toml.raul-part", list.id));
        std::fs::write(&part, &text)?;
        std::fs::rename(&part, &path)?;
        if let Some(old) = &old
            && *old != path
        {
            std::fs::remove_file(old)?;
        }
        Ok(())
    };
    if let Err(e) = write() {
        let why = format!("could not write {}: {e}", path.display());
        return refuse(out, err, &no(why.clone()), &why);
    }
    let doc = json!({ "ok": true, "id": list.id, "name": list.name, "mods": list.mods.len(),
        "path": path, "replaced": replaced });
    say(
        out,
        err,
        &doc,
        &format!("{} is in My lists ({})", list.name, path.display()),
    )
}

fn remove(
    ctx: &Context,
    flags: &Flags,
    id: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
    say: &Say<'_>,
    refuse: &Refuse<'_>,
) -> u8 {
    let no = |why: String| json!({ "ok": false, "kind": "refused", "line": null, "message": why, "problems": [] });
    let root = match instance_root(ctx, flags) {
        Ok(r) => r,
        Err(why) => return refuse(out, err, &no(why.clone()), &why),
    };
    let Some((list, path)) = own_lists(&root).into_iter().find(|(l, _)| l.id == id) else {
        let why = format!("`{id}` is not in My lists (a list raul carries cannot be removed)");
        return refuse(out, err, &no(why.clone()), &why);
    };
    match std::fs::remove_file(&path) {
        Ok(()) => say(
            out,
            err,
            &json!({ "ok": true, "id": list.id, "removed": path }),
            &format!("removed {}", list.name),
        ),
        Err(e) => {
            let why = format!("could not remove {}: {e}", path.display());
            refuse(out, err, &no(why.clone()), &why)
        }
    }
}
