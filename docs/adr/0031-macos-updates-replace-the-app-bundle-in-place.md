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
6. **Restart opens the bundle again.** The self-check runs the new program inside the bundle
   (`Contents/MacOS/raul`) before the old one exits, and at its first start, as ADR-0020 says. Restart then asks macOS to
   open the bundle as a new instance (`/usr/bin/open -n <bundle>`) and the old window closes. Opening the bundle, not
   starting `Contents/MacOS/raul` as a child of the old process, makes the new version a normal app: its own Dock icon,
   the bundle's new `Info.plist`, and no tie to the process that is closing. `-n` is needed because the old instance is
   still running when `open` is asked; without it macOS would bring that instance to the front and start nothing. A
   program run from anywhere else (a portable folder, an `AppImage`) is started directly, as before.
7. **Files the new bundle no longer has are taken out with the swap.** The running bundle's `INSTALLED-FILES.sha256`
   lists what the release put there; a listed file the new bundle does not list is moved to the previous version with
   the others (journaled, nothing put in its place). So the swapped bundle holds exactly the new release's files, and a
   rollback (after a failed check, at a start that does not confirm, or when the person asks) puts those files back with
   the rest. A file the release never listed is not touched. Folders and `AppImage`s keep ADR-0020's behaviour.
8. **A bundle in a folder the person cannot write** (for example `/Applications` for an account that is not an
   administrator) is not updated: nothing is downloaded, and the System page says, in plain words, that the app's
   folder cannot be changed, and that the new version comes from the release page or after moving the app to a folder
   the person can change. `raul` never asks for an administrator password and never runs a helper with more rights.

## Gatekeeper and code signing

- Releases build an unsigned bundle when no Apple signing secrets exist (ADR-0006). The program inside is still
  ad-hoc signed: the Apple linker signs every arm64 binary, and an arm64 program without a signature does not start.
  The ad-hoc signature travels inside the archive, so the staged program starts as the released one does.
- Gatekeeper judges files that carry the quarantine attribute. `raul` downloads with `curl` (through the Runner), which
  sets none, so neither the archive nor the staged bundle carries one. `raul` does not strip, set or read the attribute:
  stripping it would hide from Gatekeeper a file someone else put there, and the trust comes from the checked sums.
- The person approved the first copy when they first opened it (the release notes say how). An update replaces the
  files inside the bundle the person already approved, and the new files carry no quarantine attribute, so no new
  Gatekeeper question is expected. If a macOS version asks anyway, it is the same question the first install asked.
- A signed and notarised bundle is sealed: a file added beside `Contents/` or left over from an older version breaks the
  seal. Decision 7 keeps no leftovers; the bundle's own `INSTALLED-FILES.sha256` sits beside `Contents/` and moves under
  `Contents/` when signing is decided (Future work).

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
  bundle before the swap, in place of (or in addition to) the list, and the list moves under `Contents/`. Needs its own
  decision.
- A dmg update path (for people who want the dmg's own install) is not planned; the archive covers the update.

## Decisions the owner may overrule

1. The bundle archive as a new release asset, rather than unpacking the dmg with `hdiutil`.
2. Replacing the bundle's folder file by file inside `/Applications` (with `.raul-update/` beside it), not a single
   folder rename: the same journal and rollback as every other install.
3. Not clearing quarantine: `curl` does not set it, and nothing else is cleared.
4. Restarting through `open -n` rather than starting the program inside the bundle directly.
5. Taking out the files the new bundle no longer lists, rather than leaving them in the bundle.
