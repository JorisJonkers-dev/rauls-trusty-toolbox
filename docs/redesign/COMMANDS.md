<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Every raul command against the demo

The rule: the demo decides how things look, `raul` (the command line and the app) decides what exists. This table puts every
command `raul` has next to the demo screen that shows it, so that nothing a player needs is missing from the design. It was
made by looking at each screen of the demo (`../design/demo/`), not by searching for words. Sources: `raul help`
(`crates/raul-cli/src/lib.rs`), the GUI's registry (`crates/raul-gui/crates/raul-ui-service/src/registry.rs`) and
`docs/USAGE.md`.

Status words:

- **shown** means a demo screen shows it. The F-ids are in `FUNCTIONALITY.md`.
- **new in this change** means it was added to the demo with the Mod lists work.
- **missing** means a player needs it and the demo does not show it yet; the reason it was not added is in the last column.
- **CLI only on purpose** means the command is for developers, scripts or a terminal, and the player's window does not need it.
- **planned, not in raul yet** means the demo shows the design first (the demo comes before the app) and `raul` does not do it yet.

## The command line (`raul <command>`)

| Command | Demo screen | Status |
|---|---|---|
| `version` | System: parts list with the Toolbox version; top bar engine chip | shown (F-SYSTEM-02) |
| `detect` | Setup step 2 "Game", Settings "Find" | shown (F-SETUP-03, F-SETTINGS-01) |
| `space` | Setup step 3 "Storage", TTW step 3 "Space needed", Settings storage | shown (F-SETUP-04, F-TTW-04) |
| `bench` (synthetic fixtures), `bench compare`, `scene compare`, `scene soak`, `scene places` | none | CLI only on purpose: they measure raul itself or compare picture files for developers. The player has the benchmark, the pictures and the stability test on the Test tab. |
| `bench game --suite` | Mods > Test your setup > Benchmark | shown (F-TEST-03) |
| `scene run` | Mods > Test your setup > Location pictures | shown (F-TEST-04) |
| `scene sweep` | Mods > Test your setup > Stability test | shown (F-TEST-01) |
| `update check`, `status`, `download`, `install` | System: Check again, Update, progress, failed, updated | shown (F-SYSTEM-01, F-SYSTEM-03) |
| `update rollback` | System, after an update: "Go back to <version>…" | new in this change (F-EXTRA-07) |
| `update self-check` | none | CLI only on purpose: an installer and script check |
| `update auto` | Settings > Updates "Check for updates when System opens" | shown (F-SETTINGS-04) |
| `config list/get/set/unset` | Settings: game folders, storage folder, TTW package (Browse, Find) | shown (F-SETTINGS-01, F-SETTINGS-02) |
| `setup` | The setup wizard, eight steps | shown (F-SETUP-01 to F-SETUP-09) |
| `setup --resume` | The wizard continues on the same step after a restart | shown (F-SETUP-01) |
| `setup --restart` | Settings > Advanced "Start setup again…" | shown (F-SETUP-10) |
| `setup --import-mo2` | Setup step 6 (profile): "Import a profile…" under the cards: folder and profile, copy-only, progress, result with what was left out, and the refusals | new in this change (F-EXTRA-09) |
| `setup --mod <archive>` | Install mod… on Mods | shown (F-INSTALL-01) |
| `ttw` | Add Tale of Two Wastelands, four steps; step 2 now also finds or watches the Downloads folder (scenario "TTW file not in Downloads") | shown (F-TTW-01 to F-TTW-05); the Downloads watch is new in this change (F-EXTRA-06) |
| `lod plan`, `lod estimate`, `lod generate` | LOD page: Build, estimate, progress, details | shown (F-LOD-01 to F-LOD-05) |
| `lod mods` | Mods: the row `Generated LOD (<profile>)` with the `Generated` tag, `LOD out of date` or `LOD may be out of date`, and `Off` | new in this change (F-EXTRA-08) |
| `lod settings show/set/unset/reset` | LOD settings: Fine-tune, Restore defaults | shown (F-LOD-05) |
| `lod settings undo` | LOD settings: "Undo last change" | new in this change (F-LOD-05) |
| `stable record/show/revert` | Test tab: known stable setups, "Revert to last stable" | shown (F-TEST-02, F-VERS-03) |
| `addons list`, `addons apply` | Mods: the row tag "Made by raul"; raul adds the add-on when its mod is installed | new in this change (F-EXTRA-01); `apply` by hand is CLI only on purpose, as raul does it at setup and before every run |
| `modlist list`, `show` | Mods > Mod lists: choose a list; the plan | new in this change (F-LISTS-01, F-LISTS-02) |
| `modlist plan` | The plan: present, ready, to download, switched off, built by raul, where to get each, groups, order | new in this change (F-LISTS-02, F-LISTS-03) |
| `modlist export` | Mod lists > "Export profile…" | new in this change (F-IMPORT-08) |
| `modlist fetch` | Plan > "Open next 10 pages" and "Open page" | new in this change (F-LISTS-08) |
| `modlist watch` | Plan: "Waiting for the file", "Found the file", "Wrong file" with its reason, "Watching your Downloads folder" | new in this change (F-LISTS-08) |
| `modlist install` (also `--dry-run`) | Plan > "Install N mods…": the confirmation (what changes), progress, questions, summary | new in this change (F-LISTS-05, F-LISTS-06, F-LISTS-07, F-LISTS-09) |
| `nexus key set`, `status`, `clear` | Settings > Nexus Mods; a short prompt on a plan that needs the key | new in this change (F-NEXUS-01 to F-NEXUS-06) |
| `display show/set` | Settings > Game settings: resolution, frame rate limit, V-sync, and now window mode | shown; window mode new in this change (F-EXTRA-03) |
| `support-bundle` | Settings > Advanced "Make a bug report…" | new in this change (F-EXTRA-05) |
| `run`, `run --stop` | Play, Stop | shown (F-PLAY-01 to F-PLAY-04) |
| `target` | none | CLI only on purpose: the engine is part of raul, so there is one target and nothing to choose |
| `install-nv-rs` | none | gone: the command only prints that the engine needs no install |
| `help`, `nvmod-help` | the shortcuts sheet (`?`) lists keys, not commands | CLI only on purpose: the demo never shows command lines |

## Commands that come from nvmod (`raul <nvmod command>`)

| Command | Demo screen | Status |
|---|---|---|
| `install` | Install mod…: pick, options, review, progress, broken archive | shown (F-INSTALL-01 to F-INSTALL-05) |
| `install --interactive` (install options) | the options pages of the install dialog; for a Mod list, one mod after another with "n more after this" | shown; the list version is new in this change (F-LISTS-07) |
| `init` | Setup step "Storage" and "Engine" | shown |
| `profile create` and the profile commands | Profile pill menu: New, Duplicate, Rename, Delete | shown (F-PROF-01 to F-PROF-04) |
| `mods list/enable/disable/reorder/remove` | Mods list: switches, drag and Alt+Up/Down, Remove… | shown (F-MODS-01 to F-MODS-12) |
| `plugins list/enable/disable/move` | Load order | shown (F-LOAD-01 to F-LOAD-06) |
| `plugins lock` | Load order: the lock button on a plugin row, the "Locked" tag | new in this change (F-LOAD-05) |
| `sort` (preview and apply) | Load order: Sort… preview, Apply | shown (F-LOAD-05) |
| `rollback` | "Undo" in the floating bar and in the toast | shown (F-OVERLAY-02) |
| `verify` | Doctor: "Game files" and "Engine" checks, Repair | shown in part (F-DOCTOR-01 to F-DOCTOR-03); there is no separate "Verify" button, the Doctor runs it |
| `doctor` | Doctor | shown (F-DOCTOR-01 to F-DOCTOR-03) |
| `conflicts` | Mods list: a mod's details name the mods that also have its files and say which one wins | new in this change (F-EXTRA-02) |
| `tree` | none | CLI only on purpose: it prints the virtual Data folder for people who debug a load |
| `catalog` and the masterlist | System: Masterlist, Update masterlist | shown (F-SYSTEM-05) |
| `tools list` | System: parts list | shown (F-SYSTEM-02) |
| `import-mo2` | Setup step 6 | new in this change (F-EXTRA-09) |

## The window's own commands (the GUI registry)

Each id of `crates/raul-gui/crates/raul-ui-service/src/registry.rs` and the demo screen that starts it.

| Registry id | Demo screen | Status |
|---|---|---|
| `verify`, `doctor` | Doctor | shown |
| `version` | System parts | shown |
| `update-check`, `update-status`, `update-download`, `update-install` | System | shown |
| `update-rollback` | System | new in this change |
| `detect`, `space` | Setup, Settings, TTW | shown |
| `modlist-preview` | The plan (what a list would put in; nothing is written) | new in this change |
| `modlist-install` | Plan > Install, and the setup wizard's "Beautiful list" starting profile | new in this change |
| `config-list`, `config-get`, `config-set`, `config-unset` | Settings folders | shown |
| `init`, `install`, `profile-create` | Setup, Install mod, Profile menu | shown |
| `mods-list`, `mods-enable`, `mods-disable`, `mods-reorder`, `mods-remove` | Mods list | shown |
| `plugins-list`, `plugins-enable`, `plugins-disable`, `plugins-move` | Load order | shown |
| `sort-preview`, `sort-apply` | Load order | shown |
| `rollback` | Undo | shown |
| `lod-plan`, `lod-estimate`, `lod-generate` | LOD | shown |
| `lod-settings-show`, `lod-settings-set`, `lod-settings-unset`, `lod-settings-reset` | LOD settings | shown |
| `lod-settings-undo` | LOD settings | new in this change |
| `lod-mods` | Mods: the generated LOD row | new in this change (F-EXTRA-08) |
| `display-show`, `display-set` | Settings > Game settings | shown; window mode new in this change |
| `stable-revert` | Home banner, Test tab | shown |
| `stability-sweep` | Test tab | shown |
| `addons-list` | Mods list tag "Made by raul" | new in this change |
| `run`, `run-stop` | Play, Stop | shown |
| `ttw` | TTW flow | shown |
| `tools-list` | System parts | shown |
| `target-nv-rs` | Setup, engine step (the engine is not a choice) | shown as setup; there is no screen for choosing a target, on purpose |
| the Nexus key (typed job `crate::nexus`, not a registry id) | Settings > Nexus Mods | new in this change |

## What the demo shows that raul does not do yet

Each is marked "planned, not in raul yet" in `FUNCTIONALITY.md` and `TICKETS.md`, with its issue.

| Design | raul today | Issue |
|---|---|---|
| Automatic downloads with a Premium key: queue, speed, pause, resume after a restart, a damaged file downloaded again, the request limit with a time to continue, Premium ending or the key being removed during a run | The Nexus client can ask for a download link; nothing downloads with it. | #685 |
| `nxm://` links for Free accounts (the demo's Free path stays "open the page, download by hand, the Toolbox picks the file up") | No handler. | #686 |
| "My lists": a library of imported lists, Keep, Replace, Keep both, Remove | Built: `raul modlist import` keeps a checked file in the Instance's `lists` folder (`--replace`, `--keep-both`), `modlist list --instance` shows them and `modlist remove` takes one out. A list is not tied to a Profile or a machine; the folder is the library. | #690 |
| Answering a list's install questions in the window, one mod after another | A mod whose installer asks questions stays staged; the answers are given with `raul install --interactive`. Recording answers per mod is #682. | #690 (the window), #682 |
| An install run you can cancel and resume, with "n of N", the mod now installing and the minutes left; the errors "disk full" and "Instance in use" | `raul modlist install` is safe to run again, it leaves what is in the Profile alone, and it reports a failed mod without stopping. It has no cancel, no minutes left, and no named errors for a full disk or a busy Instance. | #690 |
| `url` mods downloaded with their sha256 as part of a run | The plan gives the link; nothing downloads it. | #687 |
| Limits on an imported file (2 MB, 2000 mods) | Built in `raul modlist check` and `import` (`raul_modlist::check`); `ModList::parse` itself has none. | #690 |
| Nexus allows personal keys for personal use; a public release needs an app registration or written permission. The demo has no registration or sign-in flow, and invents none. | not built | #692 |
