---
status: proposed
date: 2026-11-30
---
# Generated LOD is reused by its request and kept while a Profile or version uses it

A version saves a Profile's LOD settings (`raul-lod.toml`, ADR-0025 as amended here), and a Profile has one
generated LOD Mod (ADR-0021). Deleting a Profile or a version must therefore decide whether the LOD output it
points at may go. Two Profiles or versions often ask for the same LOD (same plugins, same settings, same world),
and building it again takes a long time. This ADR decides when built LOD is reused and when it is deleted.

## Decision

**Output is keyed by its request.** Each generate has a request digest (lodwright's digest of the request, already
kept in the marker of the LOD Mod, ADR-0021). Built output lives once per digest in
`<instance>/.raul/lod/out/<digest>/`, not per Profile. A generate whose digest already has complete output copies
it into the Profile's LOD Mod and builds nothing. A generate with a new digest builds into a temporary folder and
renames it into place only when the build succeeds, so an interrupted build leaves no half-written digest.

**A reference is a Profile or a version.** Two things hold a digest:

- a Profile whose LOD Mod was built from it (its `meta.ini` marker names the digest);
- a version whose saved `raul-lod.toml` gives that digest now (the version records the digest it was saved with).

Each digest's count is the number of such references. The count is derived from the Profiles and the version
lists on disk, not stored separately, so a crash cannot leave it wrong; it is recomputed before any deletion.

**Deletion is refcounted.** Deleting a Profile (its LOD Mod, as ADR-0021 says, after confirmation), deleting a
version, or updating or discarding a version that held a digest removes the reference. When a digest has no
references left, its output folder is deleted. A digest still in use is kept, and the output folder is never
removed while any Profile or version names it. The delete dialogs say how much LOD output will be freed and whether
any is kept because another Profile or version uses it.

**Settings are part of a version.** A version holds `raul-lod.toml` next to the other Profile files (ADR-0025
amended). A revert or "Use this version" restores the LOD settings with the rest. The built LOD is not part of the
version: after a revert, the LOD page shows the LOD as stale when its digest differs from the restored settings, and
the person generates again or picks an earlier version whose digest is still kept.

**Size on disk.** The Versions list shows the size on disk of each version's snapshot and, separately, the LOD
output a version keeps (shared output is counted once, under the first version that lists it, and is marked as
shared).

## Consequences

- The LOD output store gets a second step between "built" and "kept" (the digest folder). Migration: the existing
  per-Profile or shared `.raul/lod/out` folder is moved to digest folders on the first generate after the change;
  if the digest is unknown it is rebuilt.
- `nvmod-backup::prune` does not prune LOD output. LOD output is deleted only by this refcount, never by age.
- Storage on disk grows by one LOD output per distinct digest a Profile or kept version uses. The Storage row on the
  System page shows it, so the person can see it.
- No new file for the refcount; the count is a read of the Profiles and version lists.

## Considered options

- Keep LOD output per Profile (the state now): rejected. Duplicating a Profile copies the same output twice, and a
  deleted version would leave output nothing points at.
- Store a counter next to each digest: rejected. A crash between the count and the delete leaves a wrong count, and
  the reads are cheap enough to recompute.
- Delete LOD output with the version that made it: rejected. A second version or Profile with the same request would
  lose its LOD and have to build it again.
- Prune LOD output by age, like snapshots: rejected. LOD output is large and rebuilding it is slow, but its use is
  known exactly, so only use decides.
