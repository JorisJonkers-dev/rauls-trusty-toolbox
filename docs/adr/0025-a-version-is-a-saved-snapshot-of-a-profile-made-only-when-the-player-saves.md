---
status: accepted
date: 2026-11-30
---
# A version is a saved snapshot of a profile, made only when the player saves

The owner's rule (N2): a version is cut when the player saves, never by a change alone. After any change to a profile a
bar floats above the page and says so, names the version the profile is on, and offers **Update "<name>"** or **Save as
new version…** with a name field. Changes stay applied before a save. The demo shows this (screenshots 140 and 141;
F-VERS-04) and its Versions tab lists the versions (F-VERS-01, F-VERS-02, F-VERS-03).

Today nothing exists to build on. `raul-core/src/history.rs` is pure rules: each change makes a version, a 30 s fold
joins quick edits, and a version is a list of `nvmod-journal` ids. Nothing stores it, so no player has versions to
migrate. A list of journal ids is not a version: `nvmod_journal::prune` drops old entries, and undoing back and forth
does not return to a fixed state. This ADR replaces the fold rules and decides what a version is and where it lives.

## Decision

**What a version holds.** A real copy of what the profile holds on disk, taken by `nvmod-backup`: `modlist.txt` (the
mod order, which mods are on, and the groups, which are separators in that file), `plugins.txt`, `loadorder.txt`,
`profile.json` and every `.ini` of the profile folder (the game settings; TTW on or off is the TTW mod's line in
`modlist.txt`). Each file is stored with its size and SHA-256 in a `manifest.json` that `nvmod_backup::verify` checks.
A version also holds a name, the time it was saved, the setup signature (`raul_core::stability::signature`, computed
from the saved lists) and the snapshot it points at. A version does **not** hold: the files of any mod (a version
references mods by name, as a mod list does, ADR-0023), the generated LOD mod's files, saves, or the Toolbox's own
per-profile records (benchmarks, test log, stability). Those records are keyed by the setup signature, so a version
shows the test and benchmark that match its signature; a test started with unsaved changes has a signature that
matches no version and is tied to none.

**Where it lives.** In the Instance, so a copied Instance carries its versions and the `nvmod` command line can read
them. Snapshots are `nvmod-backup` snapshots under `.nvmod/backups/<profile>/<id>/`. A second file,
`.raul/versions/<profile>.json` (schema 1, written through a temporary file and a rename), lists the versions
(`id`, `name`, `snapshot`, `saved_at_ms`, `signature`) and says which one is `current`. A snapshot is immutable;
a version points at one. Nothing about versions goes in the Toolbox's `state.json` (per machine, lost when the Instance
moves).

**Pruning.** `nvmod-backup` prunes to the newest 10 and one per day. A snapshot that a version or a known-stable record
points at must survive that. This needs a small change in `nvmod-rs`: `prune` skips the ids listed in
`.nvmod/backups/<profile>/pinned.json` (one file per profile, so it moves with the profile's backup folder), and `list`
marks them `pinned`. This is a Component change first, then a
pointer bump here (workspace rule), before any Toolbox code.

**Changes since the version (the bar).** The profile is *changed* when the SHA-256 of any tracked file differs from the
manifest of the current version. It is computed from disk after every change and when the window gains focus, so it
also sees an edit made outside the Toolbox. Undoing back to the saved state makes the hashes equal and the bar goes
away. Nothing is kept in memory, so a **restart** or a **switch of profile** loses nothing: the changes are on disk,
each profile has its own `current`, and the bar for the profile on show is rebuilt from disk. Undo stays what it is
(the journal and the undo stack of `history.rs`); it is not a version and a save does not clear it.

**Save as new version.** The name is trimmed, 1 to 60 characters, no control characters, and unique in the profile
(case-insensitive). An empty or taken name is refused in the dialog (Enter saves). Steps: `nvmod_backup::create`
(writes to a temporary folder, nothing is left behind on failure), verify it, add the version and set it
`current`, write the list file atomically. Any step that fails changes nothing: the old list file is intact, the bar
stays, and the dialog shows the error with Copy details.

**Update "<name>".** Takes a new snapshot, then points the version at it. The old snapshot is dropped unless a
known-stable record points at it (see below). The version keeps its name and its place; its signature is recomputed.

**Never quietly replace a tested-stable setup.** A known-stable record (`raul_core::stability::KnownStable`, by
signature) pins the snapshot it was tested on. If the version's old signature is known-stable and the update changes it,
Update asks first: "Updating <name> replaces a setup that passed a stability test. Save as new version keeps both."
The default button is Save as new version. Even when the player updates anyway, the old snapshot stays pinned by the
stable record, so Revert to last stable (F-VERS-03) still has something to restore; the updated version is shown as not
tested.

**Discard changes.** Restores the current version (`nvmod_backup::restore`, which verifies the snapshot first, takes a
snapshot of the present state, and puts the present state back if a step fails). It asks first ("The changes since
<name> are dropped"). It clears the undo stack, as revert does today. The safety snapshot taken by restore is a normal
automatic backup and stays reachable with `nvmod backup list` until pruned.

**Revert and "Use this version".** The same restore, to any version of the profile, with the same confirmation (it names
the unsaved changes that are dropped, if any). Newer versions are kept. The target becomes `current`. Restore refuses
while the game runs (`nvmod_backup::game_running`).

**The first version.** A profile with no version has no `current`. The Toolbox records a hash-only *baseline* (no files)
the first time it sees the profile. After a change the bar says "Changed since you opened this profile" and offers
**Save as first version…** only; Update and Discard are not offered, because there is no snapshot to restore.
Nothing is made a version without the player's save.

**A mod that was deleted.** A version holds only references. Removing a mod from the Instance (N3) leaves versions that
name it. The delete dialog counts the versions that hold it by reading each snapshot's `modlist.txt`. Restoring such a
version is allowed and says "N mods of this version are no longer installed" first; the lines stay, and the Mods page
shows them as Folder missing. A mod that was reinstalled under the same name works again.

**Several profiles.** Versions belong to one profile. Duplicating a profile copies its versions and snapshots (the
stable setups are copied already). Renaming moves them with the profile. Deleting a profile deletes them, and the
delete dialog says how many. A switch of profile with unsaved changes asks nothing: the changes stay applied in the
profile they were made in, and the bar shows when the player comes back.

## Choices the owner made (2026-11-30)

1. **Store: pinned backups.** Snapshots stay `nvmod-backup` snapshots; `prune` skips the ids in `pinned.json`. A
   separate store and `state.json` were rejected (a second restore to keep, and versions lost with the Instance).
2. **LOD settings (`raul-lod.toml`) are left out of version 1.** A revert can leave the built LOD stale; the LOD page
   already says so. *Amended 2026-11-30 (ADR-0028): the settings are part of a version. The built LOD is not; it is
   kept by its request digest and deleted only when no Profile or version uses it.*
3. **A restored profile that is changed again:** the bar names the version it was restored from ("Changed since
   <name>") and offers Update or Save as new, with no name asked at once.
4. **Restore with missing mods is allowed**, after a warning that names how many mods are no longer installed.
5. **No limit** on versions per profile (a snapshot is a few text files of at most 16 MiB each).

## Consequences

- `history.rs` loses the version rules (fold window, version per change) and keeps the undo stack. The demo's Versions
  tab text "every change makes a version" is already replaced by F-VERS-04; its "Revert" and "Use this version" keep
  their meaning.
- Order of work: `nvmod-rs` pinned backups and `versions` listing, then a `raul versions` command group (`list`, `save`,
  `update`, `discard`, `revert`, all with `--json`), then the bar, the save dialog and the Versions tab in the window
  (ADR-0003: the GUI calls the core the same way the command line does), then the counts for the delete dialog (N3).
- Hashing the tracked files on every change reads a handful of small files; it is cheap, and it needs no watcher.
- A version is not a full backup of the mods. A player who deletes a mod folder cannot get it back from a version; the
  delete dialog says so.
- Known-stable snapshots live as long as their stable record, so forgetting a stable setup also frees its snapshot.
