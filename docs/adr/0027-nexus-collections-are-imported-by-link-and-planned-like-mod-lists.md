---
status: accepted
date: 2026-11-30
---
# Nexus collections are imported by link and planned like mod lists

A Nexus Mods collection is a curated set of mods with their files, load order and LOD choices, published by a
curator as numbered revisions. The Toolbox's own mod lists (ADR-0023) are TOML files of references. This decision
says how a Nexus collection enters Raul, what Raul asks Nexus for, and which defaults apply to its order and LOD.
It is marked **C1** in the workshop notes and is open until the owner accepts it.

**How it enters.** A person pastes a collection link (`nexusmods.com/newvegas/collections/<slug>`) in `Add from
Nexus`, or the collection is read from a file the person already has. Only links for the New Vegas game domain are
accepted; any other game is refused with the plain reason. A collection is identified by its slug and the revision
number. A collection already in Collections is not added twice; its name is shown instead.

**What Raul asks for.** Nexus Mods' public REST API (v1, ADR-0024's client) does not describe collections. The
collection data comes from Nexus's GraphQL endpoint (`https://api.nexusmods.com/v2/graphql`), where `collection`
(by `slug` and `domainName`) and `collectionRevision` (by `slug`, `revision`, `domainName`; a null revision means the
latest published one) are read. The GraphQL requests are sent through the same Transport seam as ADR-0024, with the key
only when one is saved, and never with the key on a command line. Only the field names checked against the live
schema are used; the mod-entry fields (file id, size, sources, optional flags) are confirmed against the schema in
the notes below; the md5 is not in the schema and is left out. Tests use synthetic JSON
through a fake transport; CI never reaches Nexus.

**What is stored.** A collection becomes a mod list in the profile's collection store, written by the same TOML model
as ADR-0023 with a `nexus` source (slug, revision, curator). Re-adding a newer revision replaces the list and keeps the
mods the profile already has. The revision read at add time is shown as `Revision N`; `Update to M` appears only when
a newer published revision exists.

**Order and LOD defaults.** An added collection is planned, its load order is optimised with the same sorter the
Toolbox uses for its own lists (nvmod's sort, ADR-0019), and the LOD is generated with the default settings of the
profile (ADR-0021). A person may instead choose `New profile with everything enabled`, which creates a profile whose
mods are all enabled, then runs the same sort and LOD. A collection that requires Tale of Two Wastelands is shown with
that warning and is not installed until TTW is added and enabled.

**Downloads.** With a Premium key the files are fetched automatically through the download links Nexus allows that
account (ADR-0024); without one the Toolbox opens each file page and watches the Downloads folder (ADR-0023's watch
module). Files whose size or md5 does not match are refused and retried; repeated refusal stops with the reason.
Rate-limit answers pause the run until the reset time. Premium ending mid-run stops the run and keeps what is
downloaded.

## Confirmed fields

Checked against the live schema by introspection of `https://api.nexusmods.com/v2/graphql` on 2026-12-01, without a
key. Only these names are used by the code.

- Root `collection(slug: String, viewAdultContent: Boolean, domainName: String)` and
  `collectionRevision(slug: String, revision: Int, viewAdultContent: Boolean, domainName: String)`; a null `revision`
  is the latest published one. An unknown slug answers `NOT_FOUND`, which shows the query itself validated.
- `CollectionRevision`: `revisionNumber Int`, `modCount Int`, `totalSize BigInt`, `downloadLink String`,
  `collection Collection` (`name`, `slug`), `modFiles [CollectionRevisionMod!]!`.
- `CollectionRevisionMod`: `fileId Int!`, `optional Boolean!`, `version String!`, `file ModFile`, and also
  `collectionRevisionId`, `gameId`, `id`, `updatePolicy`.
- `ModFile`: `name String`, `size Int`, `sizeInBytes BigInt`, `uri String`, `modId Int`, `mod Mod` (`name String`).

Not confirmed, and therefore not used as a source of data:

- **md5.** `ModFile` has no md5 field. A collection file is checked by its size alone; the md5 Nexus REST lookup
  (ADR-0024) could add one later. A list entry without an md5 is wanted by size.
- **Curator.** No curator field was found on `Collection` among the names checked (`editors` and `permissions` exist
  and were not read). The check screen shows the collection's name and revision, not a curator.
- **Requires Tale of Two Wastelands.** The schema has no flag. The Toolbox marks a collection as needing TTW when one
  of its files is named Tale of Two Wastelands; a collection whose TTW is named differently is shown as vanilla.

## Consequences

- The mod-entry fields are confirmed (see the notes above); md5 and the curator are not, and the code does not use
  them. Whether the owner accepts the decision as it stands is still the owner's call.
- Nexus's API terms still decide whether a personal key may drive downloads from a public release; this decision does
  not settle that.
- A collection is a curator's work. Raul shows the curator and the revision and does not redistribute any file.
