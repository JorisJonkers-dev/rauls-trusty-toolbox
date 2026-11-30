# User stories: Mod lists, the Nexus key, import and export, and the extras

Source of truth: `../design/demo/src/lists.js`, `nexus.js`, `import.js` and `extras.js`. Check: `../design/demo/test/lists.js`. Screens: `../design/screenshots/` from 90 up (the names below are the picture names in `run.js`). Notes: `COMMANDS.md` says which part is built in `raul` and which is planned.

Shared setup: the demo is set up, TTW added, profile with its mods off. Test situations are toggled with Ctrl+Shift+D.

---

### US-LISTS-01 Choose a Mod list
As a player, I want to see the Mod lists the Toolbox has and the ones I keep, so that I can pick one.
Acceptance:
- Mods has a tab `Mod lists` next to `Mod list`. It shows `Bundled with the Toolbox` with `Beautiful` (`332 mods`, its size, `Needs TTW` while TTW is not on) and `My lists`.
- `My lists` says `No lists of your own yet.` with `Import a list…` while it is empty.
- A row is a whole click target and a keyboard stop; Enter opens the plan and focuses `Back`; Back returns the focus to the row.
- The floating bar offers `Export profile…` and `Import list…`. The palette finds `Mod lists`, `Import a Mod list…` and `Export this profile as a Mod list…`.
Screens: mod-lists-choose, mod-lists-my-lists
Demo handlers: A.tab('lists'), A.mlOpen, A.mlBack, A.mlImport, A.mlExport, palItems

### US-LISTS-02 See what a list has and what it lacks
As a player, I want the plan of a list against my profile, so that I know what to get.
Acceptance:
- A header card with the list name, its text and tags (`332 mods`, size, `Needs TTW`), then four tiles: `Present`, `Ready to install`, `To download`, `Switched off`.
- Groups fold; each row has its number in the list, its name, where to get it (`Nexus Mods`, `Mod site`, `By hand`, `Made by raul`), `Off` when the list switches it off with its reason, and a state: `Present`, `In downloads`, `Failed`, `Asks questions`.
- A row opens to its file name, size, place in the list, note and reason. A mod built from the player's own files (Tale of Two Wastelands) or made by raul shows no download.
Screens: mod-list-plan, mod-list-plan-to-download
Demo handlers: mlPlan, mlRowHTML, mlDetail, A.mlRow, A.mlFold

### US-LISTS-03 Find a mod in a long list
As a player with a list of 332 mods, I want to search and filter it, so that it stays usable and fast.
Acceptance:
- Search by name and filter `All`, `Ready`, `To download`, `Present`, `Off`, each with its count.
- At most 40 rows show per group and 120 while filtering; `Show N more` and `Clear filters` say what is hidden. Folding a group keeps the keyboard focus.
Screens: mod-list-plan
Demo handlers: IN.mlq, A.mlFilt, A.mlMore, A.mlClear

### US-LISTS-04 A list that needs Tale of Two Wastelands
As a player, I want to be told when TTW is missing, so that I add it first.
Acceptance:
- A warning `<list> needs Tale of Two Wastelands` with `Add TTW…` when TTW is not added, or `Turn TTW on` when it is added but off in this profile. `Install` stays off until then.
Screens: mod-list-needs-ttw
Demo handlers: A.ttwStart, A.ttwToggle

### US-LISTS-05 Know what an install changes
As a player, I want a confirmation that says what will change in my profile, so that nothing surprises me.
Acceptance:
- `Install N mods into <profile>?` lists what is added (in list order), what is switched off as the list says, that every mod already there stays and nothing is removed, the questions that wait, that plugins are sorted afterwards and how many mods are still to download.
- Enter confirms, Escape cancels.
Screens: mod-list-install-confirm
Demo handlers: A.mlInstall, mlDlg

### US-LISTS-06 Watch an install and come back to it
As a player, I want to see the install go and to leave while it runs, so that I can do other things.
Acceptance:
- A progress card with the stage (`Installing mods`, `Sorting the plugins`), `n of N`, the mod being installed, `about m min left`, and a bar. The status line shows it on every page; `Cancel` is in the floating bar.
- Leaving the page and coming back shows the run still going. Mods are added to the profile as they are installed; the run makes one version.
Screens: mod-list-installing
Demo handlers: mlStart, mlStep, A.mlCancel, J.mlrun

### US-LISTS-07 Answer install questions, one mod after another
As a player, I want the mods whose installer asks questions to wait for me, so that I choose with the install dialog I know.
Acceptance:
- After the run, `Waiting for your answers` has `Answer…`. The install options dialog opens for each mod: `Page 1 of 2 · … · 2 more mods after this`; Enter goes on; `Skip this mod` leaves it staged; the last page installs it.
Screens: mod-list-questions
Demo handlers: A.mlAsk, A.mlAskNext, A.mlAskSkip

### US-LISTS-08 Download by hand and let the Toolbox pick the file up
As a player without Premium, I want one clear path, so that I only open the page and download.
Acceptance:
- `Open page` (or `Source link` for a by-hand mod, with its note) opens the page in the browser and the row says `Waiting for the file`; a banner says `Watching your Downloads folder`. `Open next 10 pages` does ten at a time; `Stop watching` stops.
- A matching file is picked up (`Found the file`) and the mod becomes `In downloads`. A file with the right name and the wrong size or checksum is refused: the row says why and that it was not used, and `Open page again` is offered.
Screens: mod-list-waiting-for-file, mod-list-wrong-file
Demo handlers: mlWatch, A.mlOpenPage, A.mlOpenTen, A.mlUnwatch

### US-LISTS-09 See what is still missing when it is done
As a player, I want a summary, so that I know what is left.
Acceptance:
- `N mods installed, M switched off as the list says`, with `Still to download` (`Show`), `Waiting for your answers`, `Failed` (`Retry all`) and `Plugins: Sorted`; `Done` clears it.
Screens: mod-list-done
Demo handlers: mlRunCard

### US-LISTS-10 Pick an install up again after a stop or a restart
As a player, I want to resume, so that I do not start over.
Acceptance:
- `Cancel` or closing the Toolbox leaves `Install stopped at n of N` with the reason (`You cancelled it`, `The Toolbox was closed`) and `Discard` / `Resume`. The mods already installed stay. The choose view shows the stopped run too.
Screens: mod-list-stopped
Demo handlers: A.mlResume, A.mlDiscard, mlAfterLoad

### US-LISTS-11 Understand an install error
As a player, I want plain errors with a way on, so that I can fix them.
Acceptance:
- Disk full: `Not enough space to go on` names the mod and the space it needs, with `Copy details`, `Free up space…` and `Try again`.
- A failed mod does not stop the run: its row says `Failed` with the reason and `Retry` / `Skip`, and the summary offers `Retry all`.
- Instance in use: `The Instance is in use` when the game runs; `Try again` works once it has stopped.
Screens: mod-list-error-disk, mod-list-failed-mod, mod-list-instance-in-use
Demo handlers: A.mlResume, A.mlRetry, A.mlSkip, scenarios mlDisk and mlFail

### US-LISTS-12 Start from a list in setup
As a new player, I want the profile step to offer a Mod list, so that I can start from it.
Acceptance:
- The profile step shows six cards of the same size: the three examples, `Empty`, `Beautiful list` (`Needs TTW`) and `Import a Mod list` (`From a file`).
- Choosing `Beautiful list` makes an empty profile of that name and opens its plan after setup; `Import a Mod list` opens the import.
Screens: wizard-6-profile-with-lists
Demo handlers: A.wizProf('mlist'), A.wizFinish

### US-NEXUS-01 Save a Nexus key
As a player, I want to paste my Nexus key once, so that the Toolbox can check my account.
Acceptance:
- Settings > `Nexus Mods` (folded by default, its header shows the state) has `Nexus key` with a masked field, `Get your key` (an external link) and `Save`. Saving shows `Saving…`, then `Checking…`.
- A saved key shows only dots and is never shown again, not even in the saved state of the demo. `Kept in` says `Your system keyring`, or `A private file only you can read` when the computer has no keyring.
Screens: nexus-no-key, nexus-premium, nexus-private-file
Demo handlers: nxSettings, A.nxSave, nxCheck

### US-NEXUS-02 Know what the check says
As a player, I want the check to tell me my account and what it means.
Acceptance:
- Premium: `Premium`, the account name, `450 requests left this hour, 19,400 today` and a `Planned` chip for automatic downloads (#685). Free: `Free` and `By hand`. Refused: `Nexus refused this key`. No connection: `Not checked: no connection`, the key is kept, `Check` again.
Screens: nexus-premium, nexus-free, nexus-refused, nexus-offline
Demo handlers: nxOutcome, A.nxCheck

### US-NEXUS-03 Replace or remove the key
As a player, I want to change my key or remove it.
Acceptance:
- `Replace` shows the field and focuses it. `Remove…` asks `Remove the Nexus key?` (`Files you downloaded stay.`). A key set by the `NEXUS_API_KEY` setting shows `Set outside the Toolbox` and cannot be replaced or removed here.
Screens: nexus-remove-confirm, nexus-environment
Demo handlers: A.nxReplace, A.nxRemove, A.nxRemoveOk

### US-NEXUS-04 Be asked for the key where a list needs it
As a player, I want a short prompt on the plan, so that I do not hunt for the setting.
Acceptance:
- A plan with Nexus mods to get and no key shows `Add your Nexus key` with `Not now` and `Add key…` (a small dialog with the masked field, then the result). With a Free account the plan says `Free account: download by hand`, once.
Screens: plan-key-prompt, nexus-free
Demo handlers: nxPrompt, A.nxKeyDlg

### US-NEXUS-05 Download automatically with Premium (planned, not in raul yet, #685)
As a Premium player, I want the Toolbox to download the files of a list.
Acceptance:
- `Download N mods` (up to 20 at a time) starts a queue: `Downloading`, `n of N`, the mod, `MB/s`, size so far and total, `about … left`, the next three mods as `Queued`, `Pause` and `Resume download`. A finished run says `N files downloaded and checked` with `Install…`. A run that was going at a restart comes back as `Download stopped at n of N` with `Resume`.
Screens: download-running, download-resume
Demo handlers: nxCard, nxStep, A.nxGoDl, A.nxPause, A.nxResume

### US-NEXUS-06 Understand download problems (planned, not in raul yet, #685)
As a Premium player, I want clear messages when a download cannot go on.
Acceptance:
- A damaged file: `The file was damaged. Downloading it again`. Request limit: `Nexus limit reached`, `The Toolbox continues at 14:00, in about 38 min`, `Check again`. Premium ended, or the key removed, during a run: the run stops, says how many are done and that the rest is by hand, with `Copy details`.
Screens: download-damaged, download-limit, download-premium-ended
Demo handlers: scenarios nxBad, nxLimit, nxEnd

### US-IMPORT-01 Import a Mod list from a file
As a player, I want to bring a list from a TOML file and see it before anything changes.
Acceptance:
- `Import list…` opens `Import a Mod list`: pick a file, `Browse…` or drop one. `Checking the list` shows while it is read. The preview shows the name, text, mods, groups, where they come from, what is off and how many the profile already has; `Nothing is saved` until `Keep in My lists` or `Install now…`.
- Only a small part of TOML is read, at most 2 MB and 2000 mods, and every text from the file is shown as plain text, so a list called `<img src=x onerror=…>` shows exactly that.
Screens: import-pick, import-preview, import-html-name
Demo handlers: mlReadList, tomlParse, A.mlCheck, A.mlKeep

### US-IMPORT-02 Understand why a file is refused
As a player, I want plain words and every problem at once.
Acceptance:
- Not TOML: `This is not a TOML file` and the line. Another format: `This list uses another format` with the schema it says. Another game: `This list is for another game`. Empty: `This file is empty`. Too big: its size, or `at most 2000 mods`.
- Broken rules: `This list breaks N rules` and all of them, each with its mod. `Copy details`, `Pick another`, `Close`.
Screens: import-error-not-toml, import-error-schema, import-error-game, import-error-rules, import-error-empty, import-error-big
Demo handlers: mlDlgImport

### US-IMPORT-03 A list with the same name
As a player, I want to choose between replacing and keeping both.
Acceptance:
- `<name> is already in the Toolbox` with `Replace it` / `Keep both` (the new one becomes `<name> 2`). A list that comes with the Toolbox cannot be replaced: only `Keep both`.
Screens: import-duplicate
Demo handlers: A.mlDup, mlSave

### US-IMPORT-04 A list that needs TTW
As a player, I want to keep a list I cannot install yet.
Acceptance:
- The preview warns `It needs Tale of Two Wastelands`; `Install now…` is off until TTW is added; `Keep in My lists` works.
Screens: import-needs-ttw
Demo handlers: mlDlgImport

### US-IMPORT-05 Remove a list of my own
As a player, I want to remove an imported list, knowing what stays.
Acceptance:
- `Remove list…` asks `Remove “<name>”?` and says `Mods you installed from it stay installed.` A list with no mods shows `This list has no mods`.
Screens: mod-lists-my-lists, mod-list-empty
Demo handlers: A.mlRemove, A.mlRemoveOk

### US-IMPORT-06 Export a profile as a Mod list
As a player, I want to share my setup.
Acceptance:
- `Export profile…` shows what goes in (mods and order, which are on, plugin names, Nexus ids), what stays out (mod files, game files), how many mods have no Nexus id and become `by hand`, the name, `New Vegas` / `With TTW`, and where it is saved. Done says `Only references are in it, never a mod file.` and offers `Add to My lists`.
Screens: export-form, export-done
Demo handlers: A.mlExport, A.mlExpGo, mlFromProfile

### US-EXTRA-01 Add-ons made by raul
As a player, I want to see what raul added and keep control.
Acceptance:
- Installing Street Lights TTW makes raul add `Raul Small Lamp Glow` right above it, tagged `Made by raul`. Switch it off and it stays off; remove it and raul does not add it back.
Screens: addon-made-by-raul
Demo handlers: addonAfter, CAT.rlg

### US-EXTRA-02 See file conflicts
As a player, I want to know when two mods have the same files.
Acceptance:
- A mod's details have `Conflicts`: `214 files also in Ojo Bueno Texture Pack. Ojo Bueno Texture Pack wins.` It names the mod later in the order.
Screens: mod-conflicts
Demo handlers: confRows

### US-EXTRA-03 Window mode
As a player, I want to choose fullscreen or windowed with the other display settings.
Acceptance:
- Game settings has `Window mode` (`Fullscreen`, `Windowed`) after `Frame rate limit`; it saves as you go and makes a version.
Screens: settings-window-mode
Demo handlers: A.gfxSeg('win:…')

### US-EXTRA-04 Copy details on an error
As a player, I want to copy an error to send it on.
Acceptance:
- Errors have `Copy details`: the damaged archive, a failed play check, a failed update, a failed list install, a refused import. It copies `What`, `Error`, `Detail`, `raul` and `System`, and the toast says `Details copied`.
Screens: mod-list-error-disk
Demo handlers: A.copyDetails

### US-EXTRA-05 Make a bug report
As a player, I want one file for a bug report, and to know what is in it.
Acceptance:
- Settings > Advanced `Bug report` > `Make a bug report…`: what goes in (versions, system, mods and plugins, the Doctor report, the last logs), what stays out (game files, the Nexus key), `Hide mod and plugin names`, then `Saved`: `Nothing was sent.`
Screens: bug-report
Demo handlers: A.bundleOpen, A.bundleGo

### US-EXTRA-06 Find the TTW file in Downloads
As a player, I want the Toolbox to find or wait for the TTW installer.
Acceptance:
- When the file is not in Downloads, step 2 of the TTW flow says `Not in your Downloads folder` with `Browse…`, `Find it for me` and `Watch Downloads`. `Next` waits until the file is found.
Screens: ttw-watch
Demo handlers: A.ttwFind, A.ttwWatch

### US-EXTRA-07 Lock a plugin, undo a LOD setting, go back a Toolbox version
As a player, I want the rest of what raul can do within reach.
Acceptance:
- Load order: each plugin row has a lock button (`raul plugins lock`); a locked plugin shows `Locked` and Sort leaves it where it is.
- LOD settings: `Undo restore` (`raul lod settings undo`) next to `Restore defaults`; it brings back what the last Restore defaults changed and is off before a restore and after any later change.
- System, after an update: `Go back to <version>…` (`raul update rollback`) asks first and puts the earlier version back; the update is offered again.
Screens: plugin-locked
Demo handlers: A.plugLock, A.fineUndo, A.tbBack, A.doTbBack

### US-EXTRA-08 See the generated LOD on Mods
As a player, I want to see the LOD Mod raul made, whether it is current, and to switch it off.
Acceptance:
- Once LOD is built, Mods has the row `Generated LOD (<profile>)` with the `Generated` tag; it is not counted among the mods.
- `LOD out of date` when the mods changed since the build, `LOD may be out of date` when only the quality changed; `Regenerate…` opens LOD.
- The switch turns it off; the details say `It is off. A new run keeps it off.`
- `Delete…` asks first and says the next run makes it again, on top and on.
Screens: mods-generated-lod, mods-generated-lod-stale, mods-generated-lod-off
Demo handlers: genRow, A.genToggle, A.genDelete

### US-EXTRA-09 Import a Mod Organizer 2 profile
As a player coming from Mod Organizer 2, I want to start from one of its profiles without losing it.
Acceptance:
- The setup's profile step has `Import a profile…`. The dialog picks the MO2 folder, a profile, and `Copy every file`; it says MO2 is only read.
- Progress shows the four stages and `n of N` folders; `Cancel` keeps nothing.
- The result shows folders, how many are on, plugins, hard-linked and copied files, and what was left out with severity and code.
- Refused with nothing written: not an MO2 instance, no profile, the new Instance inside the MO2 instance. When the profile files disagree every finding is listed. When a step fails the new Instance is removed again.
- `Use this profile` makes it the starting profile; the wizard shows it with `Change`.
Screens: wizard-6-mo2-link, mo2-pick, mo2-importing, mo2-done, mo2-disagree, mo2-error, mo2-failed, wizard-6-mo2-imported
Demo handlers: A.mo2Open, A.mo2Go, A.mo2Use

---

Totals: 33 stories (Mod lists 12, Nexus key 6, Import and export 6, Extras 9). See `redesign/features/lists.feature` for one scenario per story.
