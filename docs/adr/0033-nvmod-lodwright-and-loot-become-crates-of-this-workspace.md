---
status: proposed
date: 2026-12-09
---
# nvmod, lodwright and loot become crates of this workspace; nv-rs and ttwright stay submodules

Supersedes [ADR-0015](0015-one-loot-rs-through-a-patch.md) and [ADR-0018](0018-the-submodule-pins-are-the-set.md) for nvmod-rs, lodwright-rs and loot-rs. Amends [ADR-0016](0016-components-are-incorporated-libraries-called-in-process.md) and [ADR-0017](0017-first-party-packages-on-ghcr-and-linked-crates-by-git-tag.md). ADR-0018 stays in force for nv-rs and ttwright-rs, as amended by [ADR-0026](0026-the-engine-updates-on-its-own-and-works-with-any-launcher.md).

## Context

Today five Components are git submodules under `components/`, each with its own repository, release process, lock file and CI (ADR-0016, ADR-0018). `raul` links all of them in process and calls them through a library API (ADR-0016). Three of them, nvmod-rs, lodwright-rs and loot-rs, change together with `raul` all the time, and the submodule set-up costs us on every change:

- **Two pull requests for one change.** A change to a Component's API is a pull request in that repository, a release, a bump pull request here, and only then the change in `raul` that uses it. The caller cannot be reviewed beside the API it calls.
- **A stream of pointer bumps.** Every release produces a `chore(deps): bump nvmod to 0.20.0` style pull request, each running the full pipeline and each able to conflict with the next. `components/<repo>.version` files, `scripts/bump-component.sh`, `scripts/check-submodules.sh` and the self-hosted Renovate run (`.github/workflows/components.yml`, `.github/renovate-components.json`) exist only to keep this going.
- **Two paths to loot-rs.** nvmod depends on loot-rs by git tag. The root `Cargo.toml` also names loot-rs by git tag, and ADR-0015 needs a `[patch]` to `components/loot-rs` and a test that the two tags agree, so that one loot-rs is built. Local builds of an unreleased loot-rs need the patch to work at all.
- **Releases nobody asked for.** Each of the three has its own versions, changelog, release-please set-up and a published standalone program (ADR-0017). Nobody outside this project is known to depend on them. The versions exist to make the submodule pins work.

Two Components are different, and the reasons are not the same:

- **ttwright-rs** is very stable and its API rarely changes. The pin costs almost nothing and its separate history and releases are useful.
- **nv-rs** is developed separately and has a very large test suite. Folding it in would make every `raul` pull request carry that suite, or force us to fight the CI to avoid it. Its engine also updates on its own and works with any launcher (ADR-0026), so it is a product with its own release rhythm, not only a library.

### Dependencies between the Components

Checked in the current pins: nv-rs and ttwright-rs do not depend on nvmod, loot-rs or lodwright-rs, in any `Cargo.toml`. lodwright-rs does not depend on any other Component either. The only edges are inside the group being folded: nvmod depends on loot-rs (`nvmod-api`, `nvmod-cli`, `nvmod-loadorder` and `nvmod-tools`, through one workspace dependency by git tag). `raul` depends on crates of all five.

So nothing that stays a submodule needs a folded crate, and no git dependency on an archived repository is needed. If that ever changes (nv-rs or ttwright-rs wanting a loot-rs or nvmod crate), the rule is: they do not depend on `raul`'s workspace. The shared part is either moved down into the Component that stays, or the Component keeps its own copy of what it needs. We do not publish the folded crates again to serve them, and we do not point at the archived repositories, because both would bring back the release process this decision removes. This is a rule for a future case, and nothing in the migration depends on it.

## Decision

1. **nvmod-rs, lodwright-rs and loot-rs stop being submodules.** Their code moves into this repository as ordinary crates of the root Cargo workspace, flat under `crates/`, named as they are now: `crates/nvmod-*`, `crates/lodwright-*`, `crates/loot-*` (loot-rs is one crate today and arrives as `crates/loot-rs`; splitting it is not part of the move).
2. **No separate versioning or releases.** The crates carry the workspace version policy of `raul`, are not published, have no changelog or release-please file of their own, and are not pinned by tag or by `components/<repo>.version`. `raul`'s release is the only release. The standalone programs of these three on ghcr.io (ADR-0017) are no longer built. `raul` has its own command line for what a person needs.
3. **The architecture stays.** Each folded Component keeps its domain core, its ports and its adapters as separate crates, with the same dependency direction (adapters depend on the core through ports, the core depends on nothing of the outside). Each has a public API that `raul` calls (ADR-0016's job interface: typed request and result, progress, cancel, typed error). The difference is that this API may change in the same pull request as its callers, with no compatibility promise across pull requests and no deprecation period. A test that checks the dependency direction between crates stays or is added, so folding in does not let `raul` reach into an adapter.
4. **nv-rs and ttwright-rs stay git submodules** with ADR-0018 unchanged for them: pinned to a release tag, a `components/<repo>.version` file, the pointer-bump pull requests, and the lock files. ADR-0026 still describes nv-rs.
5. **One loot-rs.** Since loot-rs is a crate of the workspace, nvmod's crates depend on it by path (`workspace = true`). The git dependency, the `[patch]` and the tag-equality test of ADR-0015 are removed.
6. **The move happens after the in-flight fixes land.** It is one planned change that touches paths everywhere, so it starts only when the open fix pull requests that touch these Components or their pins are merged or closed, to avoid rebasing them over a rename.

## Benefits

- One pull request changes an API and its callers, and is reviewed as one thing. Refactoring a Component API stops being a multi-repository job.
- No pointer bumps for these three: no bump pull requests, no `.version` files for them, no self-hosted Renovate run for them, no check that a pointer is reachable.
- No loot-rs patch, and no way for two loot-rs copies to be built.
- One CI, one lock file, one `cargo deny`, one MSRV and one toolchain for the crates, instead of five copies that drift.
- Local builds and debugging use the code that is in the checkout, with no `git submodule update`, no detached HEADs (the trap in the agent contract) and no "commit in the component first".
- `raul`'s release is self-contained: its source for these crates is this tag (the GPL source offer in the release notes gets shorter).

## Downsides and how each is handled

- **Separate history would be lost.** A plain copy of the files loses `git blame` and `git log` for three repositories. We import the history instead (migration step 2), so each crate keeps its commits, authors and dates. If an import turns out to be unworkable for one repository, its archived repository stays readable and the commit that adds the crates names the source commit.
- **A larger workspace is slower to build and test.** The crates add to the workspace compile time and test time of every `raul` pull request. CI must scope its work by changed crate: build and test the changed crates and their dependents (`cargo` with the dependency graph, as `ci.yml` already does for pull requests, "build and test only what a pull request changes, and its dependents", #713), with the full run on `main` and in releases. Until the scoping covers the new crates, a path-filtered job for each group (core, adapters) is acceptable. The cost is accepted: it is smaller than the cost of the bump cycle.
- **Licence and notice files must survive.** nvmod-rs, lodwright-rs and loot-rs are GPL-3.0-only. Each crate keeps its licence and notice files: `LICENSE` at the repository root stays one file, and per-crate `LICENSE` copies, `NOTICE.md` (loot-rs), `LICENSES/` and `THIRD-PARTY-NOTICES.md` (lodwright-rs), `provenance/` and `data/` come along under the crate that owns them. `cargo about` or the existing notice generator is told about the new paths, and the licence checks (`cargo deny`, the SPDX header check) cover them. The release smoke test fails if a notice file is missing from the installer.
- **Per-component CI and tooling is lost or must be ported.** Each repository has its own `deny.toml`, `Taskfile.yml`, fuzz targets, schemas, catalogue and `xtask`. Each is either ported to the root (one `deny.toml`, fuzz targets under their crate, the schema and catalogue checks as workspace jobs) or dropped on purpose, in a list kept in the migration pull request. Nothing is dropped silently.
- **The component repositories are archived.** The three repositories get a final README pointing at the folded crates here, then are archived (read-only). Existing issues are moved or closed with a link. Open pull requests in them are merged first or recreated here.
- **External users.** None are known: the three were never published to a registry, only to ghcr.io as standalone programs (ADR-0017) and by git tag. Whoever still uses a program keeps the last published one; no new one is built. Git tags of the archived repositories stay, so a git dependency on a tag keeps working as long as the repository exists.
- **Component boundaries can erode** once nothing forces a release. Decision 3 and its dependency-direction test are the guard against that.
- **Contributors can no longer work on these three in isolation.** Anyone who wants only nvmod works inside this repository and builds the crates by name (`cargo test -p nvmod-core`).

## Migration plan

Each step is a pull request unless noted, and each leaves `main` building and green.

1. **Wait for the in-flight fixes** (decision 6), then announce a freeze on pointer bumps for the three Components, so a bump does not land in the middle.
2. **Import the history** of nvmod-rs, lodwright-rs and loot-rs with `git filter-repo --to-subdirectory-filter` (or `git subtree add` without `--squash`), at the release tags the submodules point at, so each repository's `main` history appears under its final path and merges into this repository's history with `--allow-unrelated-histories`. Tags are not imported. The import commit is a merge commit; the follow-up commits do the moves. The pull request is merged with a merge commit, never squashed, so the history survives.
3. **Place the crates.** Move each crate to `crates/<crate-name>` (for example `crates/nvmod-core`, `crates/lodwright-core`, `crates/loot-rs`). Move non-crate files with their owner: schemas, catalogue and contracts to the crate that reads them; fuzz targets under the crate they test. Keep the licence and notice files as in "Downsides".
4. **Make them workspace members.** Add the crates to `[workspace] members`, move the shared `[workspace.dependencies]` and lints from each old root `Cargo.toml` into the root, align the toolchain and MSRV to the root `rust-toolchain.toml`, and reconcile dependency versions into the single `Cargo.lock`. The path dependencies in the root `Cargo.toml` change from `components/nvmod-rs/crates/...` to `crates/...`.
5. **Remove the loot-rs git dependency and the `[patch]`** and make nvmod's crates depend on `loot-rs = { workspace = true }` by path. Delete the tag-equality test.
6. **Remove the submodules.** `git submodule deinit` and `git rm` the three paths, edit `.gitmodules` so it lists nv-rs and ttwright-rs only, and delete `components/nvmod-rs.version` and `components/lodwright-rs.version`. `.github/pull_request_template.md` keeps its submodule line, for the two that remain.
7. **Change CI.** Teach `ci.yml` to scope builds and tests by changed crate, now including these crates, and run the full workspace on `main`. Move what the old CI checked (clippy, `deny`, fuzz smoke, schema and catalogue checks) to workspace jobs. `scripts/check-submodules.sh` and `scripts/bump-component.sh` drop the three names and the special case for loot-rs. The coverage rule for new code (`ci.yml`) applies to the folded crates like any other crate. `release.yml` stops building the standalone programs of the three.
8. **Change the Component follower.** Remove nvmod-rs and lodwright-rs from `.github/renovate-components.json` and `.github/workflows/components.yml` (which then follows nv-rs and ttwright-rs only). Third-party dependencies of the folded crates now go through the repository's own `renovate.json`, and the old per-repository `renovate.json` files are not imported.
9. **Update the documents.** `CLAUDE.md`, `GLOSSARY.md` and `docs/PLAN.md` say which Components are submodules (this pull request already words them for the end state), the PLAN layout gets a crate map, and ADR-0015, ADR-0016, ADR-0017 and ADR-0018 get a note pointing here.
10. **Archive the three repositories**, only after step 8 has merged and one `raul` release has been built from the new layout: put the final README in place, close or move open issues, and archive the repository on GitHub. Their release-please and dispatch workflows are switched off first (the release workflows currently dispatch `component-release` here).

## Consequences for other ADRs

- **ADR-0018** is superseded for nvmod-rs, lodwright-rs and loot-rs: for them there is no pin, `.version` file or bump pull request; the lock file and the commit of `raul` are the set. It stands for nv-rs and ttwright-rs.
- **ADR-0015** is superseded: there is one loot-rs because there is one copy of its source, so no patch and no tag-equality test are needed.
- **ADR-0016** is amended: Components are still called in process, through the same job interface, but "Components" with a library API that is stable across releases applies only to nv-rs and ttwright-rs. For the folded crates the API is internal to the workspace. The table of "Stays a program" loses the standalone CLIs of nvmod, loot-rs and lodwright-rs, except where `raul`'s own command line exposes the same calls.
- **ADR-0017** is amended: no standalone ghcr.io packages for nvmod, lodwright-rs and loot-rs; "linked crates stay git tag dependencies" applies to nv-rs and ttwright-rs only.
- **ADR-0019** is amended in one point: nvmod's standalone command line, kept for standalone use, goes with the standalone package. The rule that `raul` orchestrates and nvmod only manages mods stands, and is now a boundary between crates inside this workspace.
- **ADR-0011, ADR-0020 and ADR-0026** are unchanged. The Rolling channel, the update of `raul` as one unit and the independent engine only concern nv-rs, which stays outside.
