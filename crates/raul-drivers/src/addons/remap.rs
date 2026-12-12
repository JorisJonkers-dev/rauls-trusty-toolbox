// SPDX-License-Identifier: GPL-3.0-only
//! The Capital remap add-on: a texture pack on the Capital Wasteland's own buildings only.
//!
//! The Mojave and the Capital Wasteland share no building meshes: the meshes of the Capital are in TTW's
//! `Fallout3 - Meshes.bsa` and in the Fallout 3 DLC archives, and no New Vegas archive holds a mesh of the same path.
//! So a Mod that holds copies of those meshes, pointing at texture files of their own, changes the Capital and nothing
//! else. That is what this add-on makes, on the player's machine, from the player's own files:
//!
//! - the meshes below `meshes\<mesh_folder>` of the listed archives, the copy the game would load (a loose copy in an
//!   enabled Mod wins over the archive copy), each with its texture paths rewritten;
//! - the texture files they now point at, at `textures\<texture_folder>\<path below textures>`, hard-linked from the
//!   pack that holds them (copied where the filesystem has no hard links).
//!
//! The packs are the Mods the player chose (`raul addons sources`), else the known packs the Profile lists, in the
//! Profile's priority order. One texture set (a diffuse map and its normal, glow and other maps) takes all it can from
//! one pack: the first pack, in order, that holds its diffuse map. Packs are never mixed inside one set, and a
//! destination file holds the bytes of one pack only; where a later set would need it from another pack, that slot
//! keeps the original path (the report counts these).
//!
//! The Mod is placed at the top of the Profile's list (so its loose meshes win), has no plugin, and carries the same
//! marker as the other add-ons, with a digest of the pack order and of every input file's size and time: a change of
//! either makes the Mod again; the player's choice to turn it off is kept.
//!
//! Known limit: texture sets that a plugin chooses (alternate textures of a base record, a `MODS` list that points at
//! a texture set record) are not rewritten. On a real Tale of Two Wastelands load order one base record of the
//! Capital had such a list (`architecture\urban\civicspace\nukacolafountain01.nif`), it is placed nowhere, and no
//! placed reference carries an alternate texture of its own, so nothing visible is missed.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lodwright_assets::Archive;
use nvmod_formats::metaini::MetaIni;
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_modinstall::mods::{Change, Place};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::retexture::{retexture, texture_key};
use super::{
    AddonState, Made, Marker, Pause, Remembered, Status, active, failed, hex, install_with, listed, mods_error,
    pause_without_trigger, read_marker,
};

const TABLE: &str = include_str!("../../data/remaps.json");

/// The most one mesh may hold when it is read out of an archive.
const MESH_CAP: u64 = 256 * 1024 * 1024;

/// A texture pack raul knows by how Nexus Mods names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    /// What people call it.
    pub name: String,
    /// The game it is made for: `fallout3` or `newvegas`.
    pub game: String,
    /// Its id on Nexus Mods (`modid` of a Mod's `meta.ini`).
    pub mod_id: u64,
    /// The start of the file name it was downloaded as (`installationFile` of a Mod's `meta.ini`).
    pub file_prefix: String,
}

/// One remap add-on of the list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remap {
    /// A stable id, for example `capital-building-textures`.
    pub id: String,
    /// Raised when what the add-on writes changes, so a Mod made by an older raul is made again.
    pub version: u32,
    /// The Mod's folder name.
    pub name: String,
    /// The plugin it is for: the add-on applies to a Profile that has it active.
    pub trigger_plugin: String,
    /// One sentence for people.
    pub summary: String,
    /// The archives whose meshes are rewritten, by file name.
    pub archives: Vec<String>,
    /// The folder below `meshes\` whose meshes are rewritten.
    pub mesh_folder: String,
    /// The folder below `textures\` the chosen textures are put in.
    pub texture_folder: String,
    /// The packs raul knows.
    pub packs: Vec<Pack>,
}

/// The remap add-ons raul knows.
///
/// # Panics
///
/// Never: the list is checked by the tests.
#[must_use]
pub fn known() -> Vec<Remap> {
    serde_json::from_str(TABLE).expect("the remap list is valid")
}

/// One input file: where it is, how big and when it was last written.
#[derive(Debug, Clone)]
struct Info {
    path: PathBuf,
    size: u64,
    mtime: u128,
}

fn info(path: &Path) -> Option<Info> {
    let meta = std::fs::metadata(path).ok()?;
    Some(Info {
        path: path.to_owned(),
        size: meta.len(),
        mtime: meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos()),
    })
}

/// Every file below `dir`, keyed by its path with `\` as the separator and in lower case, below `prefix`.
fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Info>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&entry.path(), &format!("{prefix}{name}\\"), out);
        } else if kind.is_file()
            && let Some(i) = info(&entry.path())
        {
            out.insert(format!("{prefix}{name}"), i);
        }
    }
}

/// The folder `parts` below `dir`, any case.
fn below(dir: &Path, parts: &[&str]) -> Option<PathBuf> {
    parts
        .iter()
        .try_fold(dir.to_owned(), |d, part| find_ci(&d, part))
}

/// Whether the Mod folder `dir` is one of `remap`'s known packs.
fn is_known_pack(dir: &Path, remap: &Remap) -> bool {
    let Some(bytes) = find_ci(dir, "meta.ini").and_then(|p| std::fs::read(p).ok()) else {
        return false;
    };
    let fields = MetaIni::parse(&bytes).fields();
    remap.packs.iter().any(|p| {
        fields.modid == Some(p.mod_id)
            || fields.installation_file.as_deref().is_some_and(|f| {
                f.get(..p.file_prefix.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(&p.file_prefix))
            })
    })
}

/// The source Mods, highest priority first: the player's choice, else the known packs the Profile lists (turned off
/// or not: a pack the player turned off for the Mojave is still a source).
fn sources(instance: &NvmodInstance, profile: &str, remap: &Remap, remembered: &Remembered) -> Vec<String> {
    let mods = instance.root.join("mods");
    if let Some(chosen) = remembered.sources.get(&remap.id) {
        return chosen
            .iter()
            .filter_map(|n| find_ci(&mods, n).map(|d| d.file_name().unwrap_or_default().to_string_lossy().into_owned()))
            .collect();
    }
    nvmod_modinstall::mods::list(instance, profile)
        .into_iter()
        .filter(|r| r.kind == "mod" && matches!(r.state, "enabled" | "disabled"))
        .filter(|r| !r.name.eq_ignore_ascii_case(&remap.name))
        .filter(|r| find_ci(&mods, &r.name).is_some_and(|d| is_known_pack(&d, remap)))
        .map(|r| r.name)
        .collect()
}

/// One archive the game would load.
struct ArchiveIn {
    name: String,
    file: Info,
    index: Archive,
}

/// Everything the Mod is made from.
struct Inputs {
    archives: Vec<ArchiveIn>,
    /// The meshes to rewrite: their path (`meshes\...`, lower case) and the archive that holds the one to read.
    meshes: Vec<(String, usize)>,
    /// The loose copies that win over the archive copy of a mesh in `meshes`.
    loose: BTreeMap<String, Info>,
    /// Per source, its texture files below `textures\`, keyed by their path there.
    textures: Vec<BTreeMap<String, Info>>,
}

fn wanted(path: &str, prefix: &str) -> bool {
    path.starts_with(prefix)
        && path.ends_with(".nif")
        && !path.ends_with("_lod.nif")
        && !path.contains("\\lod\\")
}

/// Read what the Mod is made from: the archives (their directories only), the loose meshes that win and the textures
/// of the sources. No archive file data is read.
fn inputs(instance: &NvmodInstance, profile: &str, remap: &Remap, sources: &[String]) -> Result<Inputs, String> {
    let enabled: Vec<String> = nvmod_modinstall::mods::list(instance, profile)
        .into_iter()
        .filter(|r| r.kind == "mod" && r.state == "enabled" && !r.name.eq_ignore_ascii_case(&remap.name))
        .map(|r| r.name)
        .collect();
    let data = find_ci(&instance.config.base, "Data");
    let mut archives = Vec::new();
    for name in &remap.archives {
        let file = enabled
            .iter()
            .find_map(|m| find_ci(&instance.mod_dir(m), name))
            .or_else(|| data.as_deref().and_then(|d| find_ci(d, name)))
            .filter(|p| p.is_file());
        let Some(file) = file.and_then(|f| info(&f)) else {
            continue;
        };
        let reader = File::open(&file.path).map_err(|e| format!("{}: {e}", file.path.display()))?;
        let index = Archive::open(&mut BufReader::new(reader))
            .map_err(|e| format!("{}: {e}", file.path.display()))?;
        archives.push(ArchiveIn {
            name: name.clone(),
            file,
            index,
        });
    }
    let prefix = format!("meshes\\{}\\", remap.mesh_folder.to_lowercase());
    let mut first: BTreeMap<String, usize> = BTreeMap::new();
    for (i, a) in archives.iter().enumerate() {
        for e in a.index.entries() {
            let path = e.path().to_lowercase().replace('/', "\\");
            if wanted(&path, &prefix) {
                first.entry(path).or_insert(i);
            }
        }
    }
    // The loose copies, the highest-priority Mod first.
    let folder: Vec<String> = std::iter::once("meshes".to_owned())
        .chain(remap.mesh_folder.split(['\\', '/']).map(str::to_owned))
        .collect();
    let parts: Vec<&str> = folder.iter().map(String::as_str).collect();
    let mut loose = BTreeMap::new();
    for m in &enabled {
        let mut here = BTreeMap::new();
        if let Some(dir) = below(&instance.mod_dir(m), &parts) {
            walk(&dir, &prefix.to_lowercase(), &mut here);
        }
        for (k, v) in here {
            if first.contains_key(&k) {
                loose.entry(k).or_insert(v);
            }
        }
    }
    let textures = sources
        .iter()
        .map(|s| {
            let mut all = BTreeMap::new();
            if let Some(dir) = find_ci(&instance.mod_dir(s), "textures") {
                walk(&dir, "", &mut all);
            }
            all
        })
        .collect();
    Ok(Inputs {
        archives,
        meshes: first.into_iter().collect(),
        loose,
        textures,
    })
}

/// The digest the marker carries: the remap's version, the source Mods in order, and the size and time of every
/// archive, every loose mesh that wins and every texture file of the sources.
fn digest(remap: &Remap, sources: &[String], inputs: &Inputs) -> String {
    let mut text = format!("remap {} {}\n", remap.id, remap.version);
    for s in sources {
        text.push_str(&format!("source {s}\n"));
    }
    for a in &inputs.archives {
        text.push_str(&format!("archive {} {} {}\n", a.name, a.file.size, a.file.mtime));
    }
    for (k, v) in &inputs.loose {
        text.push_str(&format!("mesh {k} {} {}\n", v.size, v.mtime));
    }
    for (i, t) in inputs.textures.iter().enumerate() {
        for (k, v) in t {
            text.push_str(&format!("texture {i} {k} {} {}\n", v.size, v.mtime));
        }
    }
    format!("sha256:{}", hex(&Sha256::digest(text.as_bytes())))
}

/// What the rewriting of the meshes did.
#[derive(Debug, Default)]
struct Rewritten {
    /// Meshes written.
    meshes: usize,
    /// Meshes that could not be read and were left as they are.
    unreadable: usize,
    /// Per source, the texture sets that took it.
    per_source: Vec<usize>,
    /// Slots that kept the original path because another source held the destination.
    conflicts: usize,
    /// The textures chosen: their path below `textures\` and the source they come from.
    taken: BTreeMap<String, usize>,
}

fn write_to(dir: &Path, relative: &str, bytes: &[u8]) -> Result<(), String> {
    let path = relative.split('\\').fold(dir.to_owned(), |p, part| p.join(part));
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Rewrite every mesh into `dir`, one at a time.
fn rewrite(remap: &Remap, inputs: &Inputs, dir: &Path) -> Result<Rewritten, String> {
    let mut done = Rewritten {
        per_source: vec![0; inputs.textures.len()],
        ..Rewritten::default()
    };
    let mut readers = Vec::new();
    for a in &inputs.archives {
        readers.push(BufReader::new(
            File::open(&a.file.path).map_err(|e| format!("{}: {e}", a.file.path.display()))?,
        ));
    }
    let folder = remap.texture_folder.to_lowercase().replace('/', "\\");
    for (path, archive) in &inputs.meshes {
        let bytes = if let Some(loose) = inputs.loose.get(path) {
            std::fs::read(&loose.path).map_err(|e| format!("{}: {e}", loose.path.display()))?
        } else {
            let a = &inputs.archives[*archive];
            let entry = a
                .index
                .find(path)
                .ok_or_else(|| format!("{}: `{path}` is not in it any more", a.name))?;
            a.index
                .extract(&mut readers[*archive], entry, MESH_CAP)
                .map_err(|e| format!("{}: {path}: {e}", a.name))?
        };
        let result = retexture(&bytes, &mut |_, slots| {
            let key = texture_key(slots.first()?);
            if key.is_empty() {
                return None;
            }
            let source = inputs.textures.iter().position(|t| t.contains_key(&key))?;
            let mut out = slots.to_vec();
            let mut changed = false;
            for (i, slot) in slots.iter().enumerate() {
                let k = texture_key(slot);
                if k.is_empty() || !inputs.textures[source].contains_key(&k) {
                    continue;
                }
                if done.taken.get(&k).is_some_and(|other| *other != source) {
                    done.conflicts += 1;
                    continue;
                }
                done.taken.insert(k.clone(), source);
                out[i] = format!("textures\\{folder}\\{k}");
                changed = true;
            }
            if changed {
                done.per_source[source] += 1;
                Some(out)
            } else {
                None
            }
        });
        match result {
            Ok(r) => {
                if let Some(new) = r.bytes {
                    write_to(dir, path, &new)?;
                    done.meshes += 1;
                }
            }
            Err(_) => done.unreadable += 1,
        }
    }
    Ok(done)
}

/// Put the chosen textures into the Mod's folder `dir`: hard links where the filesystem has them, else copies.
fn link_textures(remap: &Remap, inputs: &Inputs, done: &Rewritten, dir: &Path) -> Result<(), String> {
    let folder = remap.texture_folder.to_lowercase().replace('/', "\\");
    for (key, source) in &done.taken {
        let from = &inputs.textures[*source][key].path;
        let relative = format!("textures\\{folder}\\{key}");
        let to = relative.split('\\').fold(dir.to_owned(), |p, part| p.join(part));
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let _ = std::fs::remove_file(&to);
        if std::fs::hard_link(from, &to).is_err() {
            std::fs::copy(from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        }
    }
    Ok(())
}

/// The sentence that says what a made Mod holds.
fn summary_line(done: &Rewritten, sources: &[String]) -> String {
    let took: Vec<String> = sources
        .iter()
        .zip(&done.per_source)
        .map(|(s, n)| format!("{n} sets took `{s}`"))
        .collect();
    let mut line = format!("wrote {} meshes: {}", done.meshes, took.join(", "));
    if done.conflicts > 0 {
        line.push_str(&format!(
            "; {} texture slots kept their original file because another pack already held that name",
            done.conflicts
        ));
    }
    if done.unreadable > 0 {
        line.push_str(&format!("; {} meshes could not be read and were left as they are", done.unreadable));
    }
    line
}

/// One remap add-on in one Profile: what it is, what it should be, and, unless `dry_run`, the change. The rules are
/// those of [`super::apply`]'s other add-ons.
#[allow(clippy::too_many_lines)] // the cases in order: not needed, turned off, up to date, made
#[must_use]
pub fn one(instance: &NvmodInstance, profile: &str, remap: &Remap, dry_run: bool) -> AddonState {
    let dir = instance.profile_dir(profile);
    let mut remembered = Remembered::read(&dir);
    let given = remembered.given.contains(&remap.id);
    let paused = remembered.paused.contains(&remap.id);
    let mut state = AddonState {
        id: remap.id.clone(),
        version: remap.version,
        name: remap.name.clone(),
        plugin: String::new(),
        trigger_plugin: remap.trigger_plugin.clone(),
        summary: remap.summary.clone(),
        status: Status::NotNeeded,
        enabled: listed(instance, profile, &remap.name),
        changes: Vec::new(),
        error: None,
        sources: Some(Vec::new()),
    };
    let fail = |state: AddonState, why: String| failed(instance, profile, &remap.name, state, why);
    if !active(instance, profile, &remap.trigger_plugin) {
        return pause_without_trigger(
            instance,
            profile,
            &Pause {
                id: &remap.id,
                name: &remap.name,
                trigger: &remap.trigger_plugin,
                given,
                dry_run,
            },
            state,
            &mut remembered,
        );
    }
    let chosen = sources(instance, profile, remap, &remembered);
    if chosen.is_empty() {
        return state;
    }
    state.sources = Some(chosen.clone());
    // The player's choice wins: a Mod that is off (not by raul), or one raul gave that is gone, stays so.
    if !paused && (state.enabled == Some(false) || (given && state.enabled.is_none())) {
        state.status = Status::TurnedOff;
        return state;
    }
    let folder = find_ci(&instance.root.join("mods"), &remap.name);
    if folder.is_some() && folder.as_deref().and_then(read_marker).is_none() {
        return fail(
            state,
            format!(
                "a Mod `{}` that raul did not make is in the Instance; rename it to let raul add its own",
                remap.name
            ),
        );
    }
    let inputs = match inputs(instance, profile, remap, &chosen) {
        Ok(i) => i,
        Err(why) => return fail(state, why),
    };
    if inputs.meshes.is_empty() {
        return state;
    }
    let marker = Marker {
        addon: remap.id.clone(),
        version: remap.version,
        source_digest: digest(remap, &chosen, &inputs),
    };
    let current = folder.as_deref().and_then(read_marker).as_ref() == Some(&marker);
    let needs_line = state.enabled.is_none();
    let needs_on = paused && state.enabled == Some(false);
    if current && !needs_line && !needs_on {
        state.status = Status::UpToDate;
        return state;
    }
    if dry_run {
        state.status = Status::OutOfDate;
        return state;
    }
    let result = (|| -> Result<Status, String> {
        let mut status = Status::UpToDate;
        if !current || needs_line {
            let done = std::cell::RefCell::new(None);
            install_with(
                instance,
                profile,
                &Made {
                    id: &remap.id,
                    name: &remap.name,
                    for_what: &remap.trigger_plugin,
                    summary: &remap.summary,
                },
                &marker,
                |work| {
                    let made = rewrite(remap, &inputs, work)?;
                    if made.meshes == 0 {
                        return Err("no mesh of the archives uses a texture of the sources".to_owned());
                    }
                    *done.borrow_mut() = Some(made);
                    Ok(())
                },
                |mod_dir| link_textures(remap, &inputs, done.borrow().as_ref().expect("made before"), mod_dir),
            )?;
            let done = done.into_inner().expect("made");
            state.changes.push(format!(
                "{} the Mod `{}`: {}",
                if folder.is_some() { "made again" } else { "made" },
                remap.name,
                summary_line(&done, &chosen)
            ));
            if folder.is_some() {
                status = Status::Updated;
            }
        }
        if needs_line {
            nvmod_modinstall::mods::apply(
                instance,
                profile,
                &Change::Move {
                    name: remap.name.clone(),
                    to: Place::Top,
                },
                false,
            )
            .map_err(mods_error)?;
            state.changes.push(format!(
                "put the Mod `{}` at the top of the list, so its meshes win",
                remap.name
            ));
            status = Status::Added;
        }
        if needs_on {
            nvmod_modinstall::mods::apply(
                instance,
                profile,
                &Change::Enable(vec![remap.name.clone()]),
                false,
            )
            .map_err(mods_error)?;
            state.changes.push(format!(
                "turned the Mod `{}` on again: `{}` is active again",
                remap.name, remap.trigger_plugin
            ));
            if status == Status::UpToDate {
                status = Status::Updated;
            }
        }
        Remembered::set(&mut remembered.given, &remap.id, true);
        Remembered::set(&mut remembered.paused, &remap.id, false);
        remembered.write(&dir)?;
        Ok(status)
    })();
    match result {
        Ok(status) => {
            state.status = status;
            state.enabled = listed(instance, profile, &remap.name);
            state
        }
        Err(why) => fail(state, why),
    }
}
