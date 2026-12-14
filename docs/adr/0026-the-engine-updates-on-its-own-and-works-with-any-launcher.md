---
status: accepted
date: 2026-11-30
---
# The engine updates on its own, works with any launcher, and every part shows its version

The owner's request (E1 to E4): *Make it possible to update the engine independently of the launcher. Make the package
versions show up consistently and when they get updated with the toolbox. The engine should be compatible with basically
any version of the launcher; we just add features.*

Today the engine (nv-rs) is linked into `raul` (ADR-0016): one `raul` release carries one engine, the person can only
get a newer engine by getting a newer Toolbox, and System shows no part version on purpose. The engine releases
several times a day (nv-rs v0.24.0 to v0.27.0 so far), the Toolbox does not. This ADR makes the engine a program the
Toolbox starts and updates by itself, with a contract that only grows, and shows the version of every part in one way.
It replaces the parts of ADR-0005, 0011, 0016, 0017, 0018 and 0020 listed under "What this replaces". The owner approved
it on 2026-11-30 with the five decisions at the end. The order of work is: the contract in nv-rs, then the demo's System
page (screens 72 to 78), then the Toolbox code.

## Facts this rests on (read in the code on 2026-11-29, not guessed)

- The game already runs in its own process: `raul` starts itself as `raul --play-mode <DATA> [args]` and that child calls
  `fork_play::play_main` (`raul-cli/src/play.rs`, `raul-engine/src/lib.rs`). The stop file is `NV_STOP_FILE`, the exit
  codes are ADR-0016's. So the launch can be pointed at another program.
- The game run is not the only link. `raul-engine` also uses `fork-api` (install check, `API_VERSION`, `CAPABILITIES`)
  and `fork-play`; `raul-cli` uses `fork-scene` (benchmark, stability sweep, pictures). If only the game run moved, the
  checks, the benchmark and the pictures would still run the built-in engine and the person would have two engine
  versions at once. All of them need the program interface below.
- `capabilities.json` already exists and is written to `<instance>/nv-rs/` for nvmod's Doctor. `API_VERSION` is one
  integer compared at compile time; the new contract must not be an equality check on it.
- nv-rs v0.27.0 publishes `capabilities.json`, `nv-rs-capabilities.v1.json`, `release-manifest.json`,
  `nv-rs-release-manifest.v1.json`, `SHA256SUMS` (with `-macos` and `-windows` variants), a Linux x86_64 and a macOS
  universal `tar.gz` marked "dev", and for Windows x64 a "preview" zip and a setup exe.
- ADR-0011's Rolling channel is a decision only: a text search of raul's crates finds no engine download or switching
  code. ADR-0017 plans digest pins and signatures but says `raul` reads no engine package today. ADR-0020 covers only the
  Toolbox update; its journaled swap and rollback (`raul-core/src/selfupdate/swap.rs`) can be reused.
- `shell.engine_version` feeds the top bar and setup. System shows no part version on purpose; a test
  (`no_component_version_is_shown_on_the_page`, `raul-gui/src/pages/versions.rs`) guards that. E3 reverses it, so this
  decision changes first and the test with it.

Still to check (each is a task in nv-rs, not an assumption here, and each must be answered before the first engine is
offered on Stable): what is inside the v0.27.0
archives and the schema of their manifests; that each runs the same play entry as the linked engine; and what "dev"
and "preview" mean for support (is a "-dev" Linux build a build the owner would ship to a player?).

## Decision

### 1. The engine is a program with a versioned contract

The engine is shipped as a **program package** per target. `raul` starts it as a process and talks to it only through
the **engine contract** (`raul-engine/1`). Every use of the engine goes through it, so one engine version is in play at
a time:

| Use | Contract call |
|---|---|
| what it is and can do | `engine describe --json`: engine name, version, build, target, contract version, and the capability ids (the existing `nv-rs-capabilities.v1` document is its `capabilities` member) |
| the install check | `engine check --instance <dir> --json` |
| run the game | `engine play <DATA> [args]`, the stop file and the exit codes as ADR-0016 |
| benchmark, stability sweep, pictures | `engine scene run`, `engine scene sweep`, `engine bench` (the `fork-scene` calls), with the `raul-events` stream on stdout |

Every call that can take long reports progress as `raul-events` lines and stops at the next safe point when the stop
file appears, as the in-process job interface of ADR-0016 does. A call that cannot be understood (an engine that is
not a program, a contract version outside what the launcher knows) is refused with one plain line, never a crash.

**Where the contract is defined.** In nv-rs, as a Contract (ADR-0009: the producer owns it, the Toolbox keeps the
registry), with a JSON Schema in `contracts/`. That is a Component change first and then a pointer bump here, before
any Toolbox code.

### 2. Compatibility: only ever add

The engine is compatible with every launcher that knows contract major 1, and will be for as long as major 1 lasts.
The rules, for the engine and for the launcher:

1. **Additive only inside a major.** A command, a flag, a JSON field, an exit code, an event or a capability id that
   exists is never removed, renamed, or given another meaning. New things get new names. A change that cannot be
   additive is a new contract major (`raul-engine/2`), which an engine may serve **in addition** to major 1.
2. **Capabilities, not versions.** The launcher decides what it offers from the capability ids in `engine describe`,
   not from a version number. `API_VERSION` stays an integer for the engine's own use and is never compared for
   equality by the launcher. A launcher offers a feature only when the engine lists its capability, and hides it
   (with the reason, in plain words) when it does not.
3. **Unknown things are ignored.** The launcher ignores unknown JSON fields, events and capability ids; the engine
   ignores unknown flags that begin `--x-` and unknown fields in a request.
4. **A floor, not a ceiling.** The launcher declares the lowest engine it works with (a contract major and a list of
   required capability ids). An engine below the floor is not offered, and an installed one that falls below it after
   a launcher update is replaced by the built-in engine (below) with a message. There is no ceiling: a newer engine is
   never refused for being newer.
5. **One test keeps it honest.** The engine's CI runs the newest engine against every launcher release since the floor
   (the compatibility matrix job); the Toolbox's CI runs the launcher against the newest published engine and the
   oldest one it supports. A change that breaks either fails before a release.

### 3. Updating the engine

The engine is updated by itself, in the Toolbox's storage folder, never inside the install folder:

- **Where.** `<storage>/engine/<version>/` holds each installed engine, and `<storage>/engine/active.json` names the
  active one and the previous one (written atomically). The engine copy inside an Instance (`nv-rs/`, ADR-0020) stays
  what it is, the record Doctor reads: it is refreshed from the active engine when the person presses Repair or the
  Engine step runs.
- **The built-in engine.** The launcher keeps the engine it was built with (the linked crates of ADR-0016) as a
  fallback. It is the active engine when nothing else is installed, so a fresh install works offline, and it is what
  the launcher falls back to when the active engine is missing, fails its check, or is below the floor. It is never
  removed. When the built-in engine is active everything runs in the launcher's process as today; when an engine
  package is active nothing runs in the built-in one, so there is never a mix of two versions.
- **Where it comes from.** The engine's own GitHub Release, resolved for one tag and pinned (ADR-0020 rule 1). The
  release's `release-manifest.json` says which assets belong to which target; the asset is verified by its line in
  `SHA256SUMS` fetched twice, and by the manifest's hash for each file in it. Where the engine also publishes a package
  on ghcr.io, ADR-0017's digest and attestation check applies and is preferred. Only releases the engine marks
  supported for players are offered on the default channel; "dev" and "preview" builds are offered only on Rolling.
- **Channels.** *Stable* (default) offers the newest engine release the Toolbox's CI has tested against this launcher
  (a list the Toolbox release carries, `engines.toml`, one line per engine version it passed with). *Rolling*
  (opt-in, Settings) offers the newest engine release. Nothing updates without the person asking, and update checks
  carry no identifier (ADR-0005, kept).
- **Steps** (each is a press, like ADR-0020): Check, Download (verify and stage), **Update the engine** (install
  side by side, run `engine describe` and `engine check` on it, refuse and delete it if either fails, then switch the
  pointer), and **Go back** (the pointer back to the previous engine, kept until the next update). The swap and
  rollback code is the journaled swap of ADR-0020 (`raul-core::selfupdate::swap`), reused for a folder pointer.
- **While the game runs.** The Instance lock refuses the switch ("Stop the game first"); a switch takes effect for the
  next play, never inside a running game.
- **Before it is offered.** The compatibility check of ADR-0011 stays and is made concrete: the engine's contract
  major is one the launcher knows, every required capability id is present, the capability difference with the active
  engine is shown, and the Load order is still covered. The page says what the update changes (below).

### 4. Every part shows its version, one way

System lists the parts in one list with one row layout: **name, version, how it updates, and what an update
changes.** The parts are the Toolbox, the Engine, nvmod, loot-rs, lodwright-rs, ttwright-rs, and the Masterlist and
the Tale of Two Wastelands package as they are today.

- The **version** of a part comes from one place per kind: the linked Components' versions are written into the build
  (from the submodule tag and `Cargo.lock`, one `parts.json` the build embeds and the release publishes as
  `PARTS.json`, listed in `SHA256SUMS`); the engine's version is what `engine describe` of the active engine says;
  the package versions are what their own manifests say. No screen builds a version from anything else, and
  `shell.engine_version` and the setup read the same value.
- **How it updates** is one of two tags on the row: *Updates with the Toolbox* (nvmod, loot-rs, lodwright-rs,
  ttwright-rs, and the built-in engine) or *Updates on its own* (the Engine package, the Masterlist, the TTW package).
  A linked part never offers its own update.
- **What an update changes.** The Toolbox's update card lists each part as `old → new` taken from the release's
  `PARTS.json`; the engine's update card lists the engine's own release notes (the `release-manifest.json` summary),
  the capabilities it adds and removes (removal only below a new contract major), and what stays (profiles, mods,
  settings, the Instance's files). After a Toolbox update the same list says what changed, once.
- This reverses the decision that System shows no part version; the test that guards it changes in the same pull
  request.

## What this replaces

| ADR | What stands | What is replaced |
|---|---|---|
| 0005 (superseded by 0018) | the rule that nothing updates without the person asking, and that checks carry no identifier | "installers contain the nv-rs binary of the known-good set": the installer carries the built-in engine only, as the fallback; a newer engine is fetched by the engine update |
| 0011 | the Rolling channel, the compatibility check before a build is offered, side-by-side install, return in one action | "builds may be offered ahead of the newest set" is now defined (Stable and Rolling, `engines.toml`); the chain-of-sets wording is gone (0018 already removed it); the channel is no longer unbuilt: this ADR is its design |
| 0016 | everything else is linked and called in process; the play mode of `raul` stays as the built-in engine's entry; the child process, stop file and exit codes | "nv-rs is linked: everything but the game run" and "there is no separate engine program": the engine is a program with a contract, and the built-in linked engine is only the fallback; "the person sees only `raul`'s version": every part shows its version |
| 0017 | digest and attestation verification of ghcr.io packages; linked crates stay git tag dependencies | "`raul` reads none of them; the engine is linked": `raul` reads the engine package |
| 0018 | the submodule pins and lock files are the set of what is **linked**, tested on every pull request | "one `raul` version carries one engine": the set is the launcher plus the built-in engine; the active engine is outside the set and is tested by the compatibility matrix (Decision 2, rule 5) |
| 0020 | verification, the journaled swap, one previous version, the self-check, rollback, per-installer behaviour, all for the Toolbox | "the install unit includes the engine build": the engine build leaves the unit (it lives in the storage folder, so a Toolbox update never touches it); the "Instance's engine copy differs from the packaged one" note stays |

## Consequences

- nv-rs gains a program entry with the contract above and its JSON Schema, a compatibility matrix job, and a published
  list of which releases are supported for players. This comes first (Component rule).
- `raul` gains an engine client (describe, check, play, scene), an engine store with the active and previous pointer,
  the engine update flow, and a launcher floor. The linked engine stays, so nothing regresses for a person who never
  updates the engine.
- `release.yml` publishes `PARTS.json` and the Toolbox release carries `engines.toml`.
- System shows part versions; the guard test is replaced by one that checks the list and the two tags.
- A person can run a newer engine than the Toolbox was tested with on Rolling. That is their choice and Go back is one
  press away; Stable never offers an engine the Toolbox has not been tested with.
- More moving parts than one linked set: a mismatch is now possible, which is why the floor, the fallback and the
  matrix job exist. The cost of not doing it is that every engine fix needs a Toolbox release.

## Considered options

- **Keep the engine linked, release the Toolbox for every engine release**: rejected, the engine releases several
  times a day and a Toolbox release is heavier.
- **Move only the game run to a program** (the play mode already is one): rejected, the checks, benchmark and pictures
  would run another engine version than the game.
- **A version equality or a ceiling check** (the launcher refuses engines it was not built with): rejected, it is what
  the owner asked not to have; capabilities and a floor give the same safety without blocking new engines.
- **Install the engine inside the install folder with the Toolbox update unit**: rejected, a Toolbox update would
  replace or roll back the engine with it, and the engine's own update would need write access to the install.
- **A plug-in loaded into `raul`'s process**: rejected, a crash or a version mismatch would take the window with it;
  the process boundary is what ADR-0016 already chose for the game.

## Decisions made (owner, 2026-11-30)

1. The contract is `raul-engine/1`, additive only, with capability ids and a floor (no ceiling).
2. The linked engine stays as the built-in fallback; an installed engine replaces it for everything or for nothing.
3. **Stable** offers only engines the Toolbox has tested: the list is `engines.toml`, carried by each Toolbox release,
   one line per engine version that passed the compatibility matrix. **Rolling** offers the newest engine release.
   "dev" and "preview" builds are Rolling only until nv-rs says what they mean for support.
4. The engine lives in the storage folder and is outside the Toolbox's install unit.
5. System shows every part's version with "Updates with the Toolbox" or "Updates on its own"; the channel (Stable or
   Rolling) is a setting.
6. **A build from a local checkout is a development build** (owner, 2026-12-08, issue 951). Whether a build is a
   release or a development build is decided once, when it is built: the release workflow (`release.yml`) sets
   `RAUL_RELEASE_BUILD` while it compiles, and no other workflow and no local build does. `raul-core`'s `build_info`
   reads it with `option_env!` and the commit with `build.rs` (from the `.git` files, no process is started). A
   development build:
   - shows as a "local development build" with its commit wherever the Toolbox version shows: the System page, About,
     the details an error copies, the support bundle and `raul --version` (`raul version --json` keeps the plain
     version in `raul` and adds `development` and `commit`);
   - shows its engine as "built from source" (the engine linked into it, not a release);
   - offers no Toolbox update (the install is never `updatable`, and the System page says why) and no engine update
     (`raul engine status --check` offers none and `raul engine update` refuses), so a local binary is never swapped
     for a release behind the developer's back.
   Going back to an engine kept in the store, and removing one, still work. A release is never a development build:
   the choice is a constant of the program, not a setting.

> Note: the crate `fork-scene` was renamed `nv-scene` in nv-rs (its folder is `crates/nv-scene`); the name above is the one in use when this was decided. The `nv-rs-scene-*/1` schema strings did not change.
