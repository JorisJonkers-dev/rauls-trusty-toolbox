---
status: proposed
date: 2026-12-01
---
Amends [ADR-0020](0020-updating-raul-replaces-it-and-its-packages-as-one-unit.md): the "Out of scope" entry for macOS
and the dmg row of its asset table are replaced by this decision. Everything else in ADR-0020 (the journal, the lock,
the per-file checks, the one previous version, the check before the old program exits) applies unchanged.

# macOS updates replace the app bundle in place, from its own archive

A Mac install of raul is the app bundle `Raul's tRusty Toolbox.app`, copied from the dmg into `/Applications`. Until now
`raul` could not update it: the page links the release. The people who run raul on a Mac get the same update button as
Linux and Windows, with the same steps (Check, Download, Install, Restart) and the same rollback.

## Decision

1. **The unit is the app bundle's folder.** It is replaced inside the folder that holds it (normally `/Applications`).
   The bundle's files are listed in the bundle's `INSTALLED-FILES.sha256`, paths relative to the bundle.
2. **The asset is a new release file: `raul-<v>-macos-universal.app.tar.gz`.** It holds the bundle's folder and nothing
   beside it. It is built by the macOS package job of `release.yml` from the bundle cargo-packager makes, after the dmg, and it is listed
   with the other installers in `SHA256SUMS` and in the release's attestation. The dmg is not used for updates: opening
   it needs `hdiutil`, a process that asks the person to accept its licence, and it is not needed when the archive
   holds the same bundle.
3. **A Mac install that is a portable folder** (`raul-<v>-macos-universal.tar.gz`, the folder with `raul` beside
   `components/`) is updated from that tarball by the existing folder path; only the asset name is new to it.
4. **Verification is ADR-0020's**: the release pinned by tag, `SHA256SUMS` fetched twice, the archive hashed as it is
   written, the archive's top-level folder must be exactly the running bundle's folder name, every file checked against
   the bundle's inventory, no link or unlisted file, no downgrade.
5. **Quarantine is not touched.** `raul` downloads with `curl`, which sets no quarantine attribute, so the staged bundle
   carries none. Nothing is cleared, and nothing is trusted because of an attribute. If a future release is signed and
   notarised, this decision is revisited (see Future work).
6. **Restart** starts the new program inside the bundle (`Contents/MacOS/raul`) and the old one exits, as on the other
   systems. The self-check runs the new program from the bundle's new location before the old one exits, and at its
   first start, as ADR-0020 says.

## Consequences

- The release workflow gains one archive per release (macOS only), one smoke check of it (its program reports the tag's
  version, its files match its list), and one entry in the expected-installers list.
- A bundle that is not in a folder the person can write (an admin-owned `/Applications` for a standard account) is
  refused in plain words, as the other read-only installs are.
- A bundle run from anywhere else (a build, a copy outside a `.app` folder, a bundle with no folder beside it) keeps the
  release-page link.
- Apple code signing and notarisation are not part of this decision. Releases stay unsigned until the owner decides
  (ADR-0006). An unsigned bundle is replaced as any other file is; Gatekeeper does not look at files written by `raul`.

## Future work

- Signing and notarisation: when Apple signing secrets exist, the sealed bundle's signature is checked on the staged
  bundle before the swap, in place of (or in addition to) the list. Needs its own decision.
- A dmg update path (for people who want the dmg's own install) is not planned; the archive covers the update.

## Decisions the owner may overrule

1. The bundle archive as a new release asset, rather than unpacking the dmg with `hdiutil`.
2. Replacing the bundle's folder file by file inside `/Applications` (with `.raul-update/` beside it), not a single
   folder rename: the same journal and rollback as every other install.
3. Not clearing quarantine: `curl` does not set it, and nothing else is cleared.
