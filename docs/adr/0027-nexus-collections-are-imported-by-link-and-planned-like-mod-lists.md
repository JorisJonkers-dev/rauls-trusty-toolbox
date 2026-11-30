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
schema are used; the mod-entry fields (file id, md5, size, sources, optional or disabled flags, load order) are
**not yet confirmed** and must be read from the schema, and the build waits for that check. Tests use synthetic JSON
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

## Consequences

- No collection code ships until the mod-entry fields are confirmed against the GraphQL schema; the ADR then moves
  to Accepted with the confirmed field names.
- Nexus's API terms still decide whether a personal key may drive downloads from a public release; this decision does
  not settle that.
- A collection is a curator's work. Raul shows the curator and the revision and does not redistribute any file.
