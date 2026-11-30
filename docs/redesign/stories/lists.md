# User stories: Collections, the Nexus key, import and export, and the extras

Source of truth: `../design/demo/src/lists.js`, `nexus.js`, `import.js`, `extras.js`, `wizard.js` and the Collections, Settings and Installed parts of `pages.js`. Checked by `../design/demo/test/lists.js`. Screens are named by their state in `../design/demo/test/run.js`; the references below are `screenshots/NN-<state>.png`.

In the demo the list of mods that comes with a setup is a "collection": the page is Collections and the import is "Import collection…". A collection that comes from a Nexus link is a "Nexus collection"; the others are "My collections" or the bundled "Beautiful".

Shared setup: the demo is set up, TTW installed and enabled for the profile unless a story says otherwise, profile with its mods off. Test situations are toggled with Ctrl+Shift+D.

---

### US-LISTS-01 Choose a collection
As a player, I want to see the collections the Toolbox has and the ones I keep, so that I can pick one.
Acceptance:
- The Collections page (sidebar MODS) has the header "Collections" with "N collections".
- Section "Bundled with the Toolbox" (count) shows `Beautiful` (its text, `332 mods`, its size, `Requires TTW` while TTW is not enabled for the profile). The bundled collection cannot be removed.
- Section "From Nexus" (count) appears when Nexus collections were added (US-LISTS-14).
- Section "My collections" (count): `No collections of your own yet.` with `Import a collection…` and `Import from Nexus…` while it is empty.
- A row is a whole click target and a keyboard stop; Enter opens the plan and focuses `Back to Collections`; Back returns the focus to the row.
- The floating bar offers `Export profile…` (ghost), `Add from Nexus…` (secondary) and `Import collection…` (primary).
- A Nexus collection row shows `Revision N` and, when a newer revision exists, `Update to M` (US-LISTS-16).
Screens: screenshots/91-mod-lists-choose.png, screenshots/129-mod-lists-my-lists.png
Demo handlers: A.mlOpen, A.mlBack, A.mlImport, A.mlExport, A.nxcOpen, palItems

### US-LISTS-02 See what a collection has and what it lacks
As a player, I want the plan of a collection against my profile, so that I know what to get.
Acceptance:
- A header card with a back button, the collection name and text, and tags: `332 mods`, its size, `N enabled in <profile>`, `Requires TTW` and `My collection` (not for bundled ones).
- Four tiles: `Present`, `Ready to install`, `To download`, `Disabled`.
- Groups fold; a group head reads `N of M present` (or `N of M` while filtering); each row has its number in the collection, its name, where to get it (`Nexus Mods`, `Mod site`, `By hand`, `Built from your files`, `Built by the Toolbox`, `Made by raul`), `Disabled` when the collection switches it off (with its reason in the sub line), and a state: `Present`, `In downloads`, `Failed`, `Asks questions`, `Requires TTW` (the mod built from the player's own files), or nothing while it is to download.
- A row opens to its file name, size, place in the collection, note and reason. A mod built from the player's own files or by the Toolbox shows no download.
Screens: screenshots/92-mod-list-plan.png, screenshots/159-mod-list-plan-counts.png
Demo handlers: mlPlan, mlRowHTML, mlDetail, A.mlRow, A.mlFold

### US-LISTS-03 Find a mod in a long collection
As a player with a collection of 332 mods, I want to search and filter it, so that it stays usable and fast.
Acceptance:
- Search field `Search the collection`; filter segments `All N`, `Ready N`, `To download N`, `Present N`, `Disabled N`, each with its count.
- At most 40 rows show per group, 120 while filtering; `Show N more` shows the rest of a group. An empty result says `No mods match “…”.` with `Clear filters`. Folding a group keeps the keyboard focus.
- Filter `Disabled` shows the mods the collection switches off, with `Replaced by the LOD the Toolbox builds` as their reason.
Screens: screenshots/93-mod-list-plan-to-download.png
Demo handlers: IN.mlq, A.mlFilt, A.mlMore, A.mlClear

### US-LISTS-04 A collection that needs Tale of Two Wastelands
As a player, I want to be told when TTW is missing, so that I add it first.
Acceptance:
- A warning `<collection> requires Tale of Two Wastelands` with `Install TTW…` when TTW is not installed, or `Enable TTW` when it is added but off for this profile. `Install N mods…` stays disabled until then, with the reason as its title.
Screens: screenshots/94-mod-list-needs-ttw.png
Demo handlers: A.ttwStart, A.ttwToggle

### US-LISTS-05 Know what an install changes
As a player, I want a confirmation that says what will change in my profile, so that nothing surprises me.
Acceptance:
- `Install N mods into <profile>?` with rows: `Adds` (N mods, in collection order), `Disabled` (when the collection switches some off, as it says), `Stays as it is` (every mod the profile already has; nothing is removed), `Questions` (the mods that ask install options; they wait for you), `Afterwards` (the plugins are sorted), `Not yet` (N mods still to download).
- `Cancel` and `Install`. Enter confirms, Escape cancels.
Screens: screenshots/95-mod-list-install-confirm.png
Demo handlers: A.mlInstall, mlDlg, A.mlGo

### US-LISTS-06 Watch an install and come back to it
As a player, I want to see the install go and to leave while it runs, so that I can do other things.
Acceptance:
- A progress card with the stage (`Installing mods`, then `Sorting the plugins` with `The last step`), `n of N · <mod> · about m min left` and a bar. The status line shows it on every page; the Collections page shows a banner `Installing <collection> · n of N` with `Show`. The floating bar offers `Cancel`.
- Leaving the page and coming back shows the run still going. Mods go into the profile as they are installed; the run makes one version.
- When it ends the toast reads `Installed N mods from <collection>`.
Screens: screenshots/96-mod-list-installing.png
Demo handlers: mlStart, mlStep, A.mlCancel, J.mlrun

### US-LISTS-07 Answer install questions, one mod after another
As a player, I want the mods whose installer asks questions to wait for me, so that I choose with the install dialog I know.
Acceptance:
- After the run, `Waiting for your answers` (count) has `Answer…`. The dialog `<mod> · install options` shows `Page 1 of 2 · <group> · 2 more mods after this`; options are radio buttons or check boxes; `Skip this mod` leaves it waiting; `Back` (from page 2), and `Next`, or `Install` on the last page.
- Answers install the mod and the toast reads `Installed with your choices`; a skip reads `Skipped. It stays waiting.`
Screens: screenshots/98-mod-list-questions.png, screenshots/138-install-options-picture.png
Demo handlers: A.mlAsk, A.mlAskNext, A.mlAskSkip, A.mlAskBack

### US-LISTS-08 Download by hand and let the Toolbox pick the file up
As a player without Premium, I want one clear path, so that I only open the page and download.
Acceptance:
- `Open page` (or `Source link` for a by-hand mod, with its note) opens the page in the browser; the toast reads `The page for <mod> opened in your browser`; the row says `Waiting for the file` and the banner `Watching your Downloads folder` with `Stop watching` appears. `Open next 10 pages` does ten at a time.
- A matching file is picked up: the row says `Found the file`, then the mod is `In downloads`. A file with the right name but the wrong size or checksum is refused: the row says why and that it was not used, with `Open page again`.
Screens: screenshots/99-mod-list-waiting-for-file.png, screenshots/100-mod-list-wrong-file.png
Demo handlers: mlWatch, A.mlOpenPage, A.mlOpenTen, A.mlUnwatch

### US-LISTS-09 See what is still missing when it is done
As a player, I want a summary, so that I know what is left.
Acceptance:
- A card with `N mods installed, M disabled as the collection says`, rows `Still to download` (`Show`), `Waiting for your answers` (`Answer…`), `Failed` (`Retry all`) and `Plugins` (`Sorted`); `Done` clears it.
Screens: screenshots/97-mod-list-done.png
Demo handlers: mlRunCard

### US-LISTS-10 Pick an install up again after a stop or a restart
As a player, I want to resume, so that I do not start over.
Acceptance:
- `Cancel`, or closing the Toolbox, leaves a banner `Install stopped at n of N` with the reason (`You cancelled it`, or `The Toolbox was closed`), `The mods installed so far stay.`, and `Discard` / `Resume`. The mods already installed stay. The Collections page shows the stopped run too.
Screens: screenshots/101-mod-list-stopped.png
Demo handlers: A.mlResume, A.mlDiscard, mlAfterLoad

### US-LISTS-11 Understand an install error
As a player, I want plain errors with a way on, so that I can fix them.
Acceptance:
- Disk full: `Not enough space to go on` names the mod and the space it needs and the free space, says how many are installed, with `Copy details`, `Free up space…` and `Try again`.
- A failed mod does not stop the run: its row says `Failed` with the reason and `Retry` / `Skip`; the summary offers `Retry all`.
- Instance in use: `The Instance is in use` with `Close the game or the other Toolbox window, then try again.`, `Copy details` and `Try again`.
Screens: screenshots/102-mod-list-error-disk.png, screenshots/103-mod-list-failed-mod.png, screenshots/104-mod-list-instance-in-use.png
Demo handlers: A.mlResume, A.mlRetry, A.mlSkip, scenarios mlDisk and mlFail

### US-LISTS-12 Start from a collection in setup
As a new player, I want the profile step to offer a collection, so that I can start from it.
Acceptance:
- The profile step shows five cards: the three examples, `Empty` and `Import a collection` (`From a file`). `Beautiful` is the card for the Beautiful collection (`requires TTW`); there is no separate `Beautiful list` card.
- Every card with mods except `Empty` makes the Mods step (US-LISTS-13). `Import a collection` takes its file on that step (US-IMPORT-01).
Screens: screenshots/90-wizard-6-profile-with-lists.png
Demo handlers: A.wizProf('beaut'), A.wizFinish

### US-LISTS-13 Mods step of a collection profile in setup
As a new player who chose a collection, I want to install its mods during setup, or finish later, so that setup does not wait on a long download.
Acceptance:
- A Mods step appears after the profile step (the header counts 9 steps). Heading `Mods`; text `Raul gets the mods of <collection> and installs them in order. With a Premium Nexus key it downloads for you.`
- The Nexus Mods section is open with the key field; the key prompt is not shown on this step.
- The plan of the collection follows (tiles, search, filters, groups, rows) and the same install dialog (US-LISTS-05) applies.
- The next button reads `Next: N mods missing` while mods are still to install and is disabled; `Skip for now` (ghost) moves on to LOD with the rest left for later (US-START-18).
- While `Beautiful` needs TTW, the warning `Beautiful requires Tale of Two Wastelands` with `Install TTW…` shows on this step.
- The Done summary does not list the Mods step.
Screens: screenshots/90-wizard-6-profile-with-lists.png (the step itself has no picture yet)
Demo handlers: wizEnter (step 6), A.wizModsLater, wizModsLeft, mlPlanParts

### US-LISTS-14 Add a collection from a Nexus link
As a player, I want to paste a collection link from Nexus Mods, so that its mods come in with the profile and its LOD.
Acceptance:
- `Add from Nexus…` (Collections) or `Import from Nexus…` (empty My collections) opens `Add from Nexus`: `Paste the link of a collection from Nexus Mods.`, the field `Collection link` (placeholder `nexusmods.com/games/newvegas/collections/…`), `Use an example link`, `Cancel` and `Check`.
- A link that is not a New Vegas collection gives `This is not a link to a New Vegas collection on Nexus Mods`; one already in Collections gives `“<name>” is already in Collections`.
- `Check` shows `Checking the link` / `Asking Nexus Mods`, then the preview: curator, revision, mods in N groups, size, and `Downloads` (`Automatic with your Premium account` or `By hand. The Toolbox picks the files up.`). `Add it as` offers `New profile with everything enabled` (with a name field) or `Add to <profile>`; a requirement of TTW is shown as a warning. `Back` and `Add collection`.
- `Add collection` adds the collection and shows the card `Adding <collection>` `to <profile>` with the rows `Download` (or `Download by hand`), `Install`, `Sort the load order` and `Build the LOD`, each `Waiting`, a percentage or `Done`; `Cancel` stops it.
- When done the banner reads `<collection> is in <profile>` with `Installed, sorted, and the LOD is built with the default settings.`, `Switch to <profile>` (when another profile is active) and `Done`.
Screens: no picture in the state list yet
Demo handlers: A.nxcOpen, A.nxcSample, A.nxcCheck, A.nxcMode, A.nxcGo, A.nxcCancel, A.nxcDone, nxcCard

### US-LISTS-15 Add a Nexus collection without Premium
As a player without Premium, I want the Toolbox to wait for my downloads and go on by itself, so that I only open the pages.
Acceptance:
- Without a Premium key the card's first row reads `Download by hand` and shows `n of N here` while it waits; the Toolbox watches Downloads for every file of the collection.
- `Cancel` and `Show the collection` (sec) are offered. When the last file is here the card says `All the files are in your downloads` (toast) and the run goes on.
Screens: no picture in the state list yet
Demo handlers: nxcBegin, nxcHere, nxcKick, nxcStep

### US-LISTS-16 Update a collection from Nexus
As a player, I want to see when a Nexus collection has a newer revision and take it, so that I keep up with its author.
Acceptance:
- A Nexus collection row shows `Revision N`; when a newer one exists it also shows `Update to M` (secondary, refresh icon).
- `Update to M` adds the collection again into the profile that holds it, with the same card as US-LISTS-14; the revision then reads M.
Screens: no picture in the state list yet
Demo handlers: nxcRowEnd, nxcUpdate

### US-LISTS-17 Enable a collection's mods for the current profile from its list
As a player, I want to switch on the mods of a collection that are in my profile without leaving the list, so that I need not search Installed for each one.
Acceptance:
- A row of a mod that the profile already has (`Present`) shows a check box `<mod> enabled in <profile>` or `disabled`; ticking it enables or disables that mod in the profile.
- The plan's header tag reads `N enabled in <profile>` (ok when N is above zero).
- `Enable all for <profile>` (secondary, check icon) enables every installed mod of the collection in one change. It is disabled, with the reason as its title, when no mod of the collection is installed yet or when all of them are enabled already.
Screens: no picture in the state list yet
Demo handlers: A.mlModToggle, A.mlAllOn, mlProfMod

### US-NEXUS-01 Save a Nexus key
As a player, I want to paste my Nexus key once, so that the Toolbox can check my account.
Acceptance:
- Settings > `Nexus Mods` (folded by default; its header shows the state) has `Nexus key` with the sub line `Checks your account. Premium downloads automatically.`, a masked field, `Get your key` (opens the Nexus page in the browser) and `Save`. Saving shows `Saving…`, then the account row shows `Checking…`.
- A saved key shows only dots and is never shown again, not even in the saved state of the demo. `Kept in` says `Your system keyring`, or `A private file only you can read` when the computer has no keyring.
Screens: screenshots/105-nexus-no-key.png, screenshots/110-nexus-private-file.png
Demo handlers: nxSettings, A.nxSave, nxCheck

### US-NEXUS-02 Know what the check says
As a player, I want the check to tell me my account and what it means.
Acceptance:
- Premium: `Premium` tag, the account name (`Example account`), `450 requests left this hour, 19,400 today` and `Downloads` `Automatic`. Free: `Free` and `By hand`. Refused: `Not checked` with `Nexus refused this key. Replace it, or remove it.`. No connection: `Not checked`, `No connection to Nexus. The key is kept.`. `Check` runs the check again.
- A check result also shows as a toast: `Key checked: Premium account`, `Key checked: Free account`, `Nexus refused this key` or `Could not reach Nexus. The key is kept.`.
Screens: screenshots/106-nexus-premium.png, screenshots/107-nexus-free.png, screenshots/108-nexus-refused.png, screenshots/109-nexus-offline.png
Demo handlers: nxOutcome, A.nxCheck

### US-NEXUS-03 Replace or remove the key
As a player, I want to change my key or remove it.
Acceptance:
- `Replace` shows the field and focuses it. `Remove…` asks `Remove the Nexus key?` with `Files you downloaded stay.` and `Remove key`. A key set by the `NEXUS_API_KEY` setting shows `Set outside the Toolbox` and `Replace` and `Remove…` are disabled.
Screens: screenshots/112-nexus-remove-confirm.png, screenshots/111-nexus-environment.png
Demo handlers: A.nxReplace, A.nxRemove, A.nxRemoveOk

### US-NEXUS-04 Be asked for the key where a collection needs it
As a player, I want a short prompt on the plan, so that I do not hunt for the setting.
Acceptance:
- A plan with Nexus mods to get and no key shows `Add your Nexus key` (`Premium downloads automatically. Without it you download by hand.`) with `Not now` and `Add key…`. The dialog `Nexus key` has the masked field and `Get your key`; after saving it shows `Premium account`, `Free account`, `Nexus refused this key` or `Saved, but not checked`.
- With a Free account the plan says `Free account: download by hand` with `Got it`, once. A refused key shows `Nexus refused your key` with `Open Settings`; an unchecked key shows `Your key could not be checked` with `Check again`.
Screens: screenshots/113-mod-list-key-prompt.png, screenshots/107-nexus-free.png
Demo handlers: nxPrompt, A.nxKeyDlg, A.nxHide, A.nxHideFree

### US-NEXUS-05 Download a collection's files automatically with Premium
As a Premium player, I want the Toolbox to download the files of a collection for me.
Acceptance:
- `Download N mods` (up to 20 at a time) starts a queue: `Downloading`, `n of N`, the mod, `MB/s`, the size so far of the total, `about … left`, the next three mods as `Queued`, `Pause` and `Resume download`. A finished run says `N files downloaded and checked` with `Done` and `Install…`. A run stopped at a restart shows `Download stopped at n of N` with `Discard` and `Resume`.
Screens: screenshots/114-mod-list-download-running.png
Demo handlers: nxCard, nxStep, A.nxGoDl, A.nxPause, A.nxResume

### US-NEXUS-06 Understand download problems
As a Premium player, I want clear messages when a download cannot go on.
Acceptance:
- A damaged file: `The file was damaged. Downloading it again`. Request limit: `Nexus limit reached`, `The Toolbox continues at <time>, in about N min`, `Check again`. Premium ended, or the key removed, during a run: the run stops, says how many are downloaded and that the rest is by hand, with `Copy details` and `Got it`.
Screens: screenshots/115-mod-list-download-damaged.png, screenshots/116-mod-list-download-limit.png, screenshots/117-mod-list-download-premium-ended.png
Demo handlers: scenarios nxBad, nxLimit, nxEnd

### US-IMPORT-01 Import a collection from a file
As a player, I want to bring a collection from a TOML file and see it before anything changes.
Acceptance:
- `Import collection…` opens `Import a collection` with the list of TOML files in the downloads folder, `Drop a .toml file here`, `Browse…`, `Cancel` and `Check`. `Checking the collection` shows while it is read.
- The preview shows the name, text, mods and groups, where they come from (`Nexus`, `Mod sites`, `By hand`, `Built from your files`), how many are disabled and how many the profile already has. `Nothing has changed yet. It is kept in My collections either way.` `Keep in My collections` saves it; `Install now…` installs it (US-LISTS-05).
- Only a small part of TOML is read, at most 2 MB and 2000 mods, and every text from the file is shown as plain text, so a collection called `<img src=x onerror=…>` shows exactly that.
Screens: screenshots/118-import-pick.png, screenshots/119-import-preview.png, screenshots/127-import-html-name.png
Demo handlers: mlReadList, tomlParse, A.mlCheck, A.mlKeep, A.mlFileSel

### US-IMPORT-02 Understand why a file is refused
As a player, I want plain words and every problem at once.
Acceptance:
- Not TOML: `This is not a TOML file` and the line. No format line: `This collection has no format line`. Another format: `This collection uses another format` with the format it names. Another game: `This collection is for another game`. Empty: `This file is empty`. Too big: `This file is too big` with its size, or the mod limit.
- Broken rules: `This collection breaks N rules` and all of them, each with its mod. `Copy details`, `Close`, `Pick another`.
Screens: screenshots/121-import-error-not-toml.png, screenshots/122-import-error-schema.png, screenshots/123-import-error-game.png, screenshots/124-import-error-rules.png, screenshots/125-import-error-empty.png, screenshots/126-import-error-big.png
Demo handlers: mlDlgImport, mlReadList

### US-IMPORT-03 A collection with the same name
As a player, I want to choose between replacing and keeping both.
Acceptance:
- `<name> is already in the Toolbox` with `Replace it` / `Keep both` (the new one becomes `<name> 2`). A collection that comes with the Toolbox cannot be replaced: the banner says `It comes with the Toolbox. Keep both.` and only `Keep both` is offered.
Screens: screenshots/120-import-duplicate.png
Demo handlers: A.mlDup, mlSave

### US-IMPORT-04 A collection that needs TTW
As a player, I want to keep a collection I cannot install yet.
Acceptance:
- The preview warns `It requires Tale of Two Wastelands`; `Install now…` is disabled until TTW is enabled, and `Keep in My collections` works.
Screens: screenshots/128-import-needs-ttw.png
Demo handlers: mlDlgImport

### US-IMPORT-05 Remove a collection of my own
As a player, I want to remove an imported collection, knowing what stays.
Acceptance:
- `Remove collection…` asks `Remove “<name>”?` and says `Mods you installed from it stay installed.`, with `Cancel` and `Remove collection`. A collection with no mods shows `This collection has no mods.`. The bundled `Beautiful` has no remove button; imported and Nexus collections have one.
Screens: screenshots/129-mod-lists-my-lists.png, screenshots/130-mod-list-empty.png
Demo handlers: A.mlRemove, A.mlRemoveOk

### US-IMPORT-06 Export a profile as a collection
As a player, I want to share my setup.
Acceptance:
- `Export profile…` opens `Export <profile> as a collection`: the name field `Name of the collection`, `Made for` (`New Vegas` or `With TTW`), `Save to` with the path `Documents\Collections\<name>.toml` and `Choose…`.
- It shows what goes in (`Mods and order`, `Which are enabled`, `Plugin names`, `Nexus ids`) and what stays out (`Mod files`, `Game files`), and how many mods have no Nexus id (they become `by hand` with a note).
- `Export` shows `Exporting` / `Writing the collection`; then `Saved`: `<name>.toml`, `N mods. Only references are in it, never a mod file.`, with `Add to My collections` and `Done`.
Screens: screenshots/131-export-form.png, screenshots/132-export-done.png
Demo handlers: A.mlExport, A.mlExpGo, mlFromProfile

### US-EXTRA-01 Add-ons made by raul
As a player, I want to see what raul installed and keep control.
Acceptance:
- Installing Street Lights TTW makes raul add `Raul Small Lamp Glow` right above it; the toast reads `Raul installed its add-on Raul Small Lamp Glow` and the row is tagged `Made by raul`. Switch it off and it stays off; remove it and raul does not add it back.
Screens: screenshots/133-addon-made-by-raul.png
Demo handlers: addonAfter, CAT.rlg

### US-EXTRA-02 See file conflicts
As a player, I want to know when two mods have the same files.
Acceptance:
- A mod's details have `Conflicts`: `214 files also in Ojo Bueno Texture Pack. Ojo Bueno Texture Pack wins.` It names the mod later in the order.
Screens: screenshots/134-mod-conflicts.png
Demo handlers: confRows

### US-EXTRA-03 Window mode
As a player, I want to choose fullscreen, borderless or windowed with the other display settings.
Acceptance:
- Game settings > Display has `Window mode` with `Fullscreen`, `Borderless` and `Windowed`, after `Resolution` and before `Frame rate limit`.
- The change is a draft until `Save changes` in the bar `Unsaved settings` (`Discard` or `Save changes`); saving removes the bar and shows no toast.
- With `Borderless`, Resolution reads `Uses the display’s resolution`.
Screens: screenshots/135-settings-window-mode.png
Demo handlers: A.gfxSeg, gsSave, gsDiscard

### US-EXTRA-04 Copy details on an error
As a player, I want to copy an error to send it on.
Acceptance:
- Errors have `Copy details`: a damaged archive, a failed play check, a failed update, a failed collection install, a refused import, a Premium that ended during a Nexus download. It copies `What`, `Error`, `Detail`, `raul` and `System`, and the toast says `Details copied`.
Screens: screenshots/102-mod-list-error-disk.png
Demo handlers: A.copyDetails

### US-EXTRA-05 Make a bug report
As a player, I want one file for a bug report, and to know what is in it.
Acceptance:
- Settings > Advanced, row `Bug report` (`One zip with versions, system and logs. Nothing is sent.`), button `Make a bug report…`: what goes in (`Versions`, `System`, `Mods and plugins`, `Doctor report`, `Last logs`), what stays out (`Game files`, `Your Nexus key`), the switch `Hide mod and plugin names`, then `Save the zip`.
- Saved: `raul-bug-report.zip`, `In your Documents folder. Nothing was sent. Attach it to your report.`, with `Show in folder` and `Done`.
Screens: screenshots/136-bug-report.png
Demo handlers: A.bundleOpen, A.bundleGo, A.bundleHide

### US-EXTRA-06 Find the TTW file in Downloads
As a player, I want the Toolbox to find or wait for the TTW installer.
Acceptance:
- On the TTW page (step 2 `TTW file`) and on the setup TTW step, when the file is not in Downloads the row says `Not found`, with `Browse…` and `Find`, and the text `Download the TTW installer file, then Browse to it or let Find look in your Downloads.`.
- `Find` looks in Downloads; when the file is not there it shows `Watching Downloads` with `Waiting for the file`; when it arrives the toast reads `<file> arrived in your Downloads` and the row says `Found`. The next step stays off until the file is `Found`.
Screens: screenshots/137-ttw-watch.png
Demo handlers: A.ttwFind, ttwFileRow, scen "ttwFile"

### US-EXTRA-07 Lock a plugin, undo a LOD setting, go back a Toolbox version
As a player, I want the rest of what raul can do within reach.
Acceptance:
- Load order: each plugin row has a lock button; a locked plugin shows `Locked` and Sort leaves it where it is.
- LOD settings: `Undo restore` next to `Restore defaults`; it brings back what the last restore changed. `Restore defaults` asks `Restore the default LOD settings?` first. `Undo restore` is off before a restore and after any later change.
- System, after an update: `Go back to <version>…` asks `Go back to Raul’s Toolbox <version>?` (`Go back`) and puts the earlier version back; the update is offered again.
Screens: screenshots/143-plugin-locked.png, screenshots/158-lod-settings-undo-restore.png, screenshots/157-lod-settings-restore-confirm.png
Demo handlers: A.plugLock, A.fineUndo, A.fineReset, A.tbBack, A.doTbBack

### US-EXTRA-08 See the generated LOD on Mods
As a player, I want to see the LOD Mod raul made, whether it is current, and to switch it off.
Acceptance:
- Once LOD is built, Installed has the group `Generated LOD` with the row `Generated LOD (<profile>)` tagged `Generated`; it is not counted among the mods.
- `LOD out of date` when the mods changed since the build, `LOD may be out of date` when only the quality changed; its details say `Regenerate it to bring it up to date.` and `Regenerate…` opens LOD.
- The switch turns it off; the row shows `Disabled` and the details say `It is disabled. A new run keeps it disabled.`
- `Delete…` asks `Delete the generated LOD?` and says the next LOD run makes it again, on top of the list and enabled.
Screens: screenshots/144-mods-generated-lod.png, screenshots/145-mods-generated-lod-stale.png, screenshots/146-mods-generated-lod-off.png
Demo handlers: genRow, A.genToggle, A.genDelete, A.doGenDelete

### US-EXTRA-09 Import a Mod Organizer 2 profile in setup
As a player coming from Mod Organizer 2, I want to start from one of its profiles without losing it.
Acceptance:
- The setup's profile step has the banner `Coming from Mod Organizer 2?` with `Import a profile…`. The dialog `Import from Mod Organizer 2` picks the MO2 folder and a profile, has `Copy every file` (off: files are hard-linked where they can be) and says `Pick your Mod Organizer 2 folder. It is only read: nothing in it changes.`.
- Progress shows the four stages (`Reading the profile`, `Checking that the three profile files agree`, `Copying the profile files`, `Mirroring the mod folders` with `n of 41 folders`); `Cancel` keeps nothing (`You cancelled it. Nothing was kept.`).
- The result `Profile <name> imported` shows the folders and how many are enabled, the plugins, hard-linked and copied files, and what was left out with its severity and code. `Use this profile` makes it the starting profile.
- Refused with nothing written: `That folder is not a Mod Organizer 2 instance` and `The MO2 instance has no profile` (`Nothing was imported`); when the profile files disagree `The profile files disagree` lists every finding with `Nothing was written`; a failed step shows `The import stopped` / `Nothing was kept`.
- After `Use this profile` the profile step shows `<profile>, from Mod Organizer 2` with `Change`, and setup starts with that profile.
Screens: screenshots/147-wizard-6-mo2-link.png, screenshots/148-mo2-pick.png, screenshots/149-mo2-importing.png, screenshots/150-mo2-done.png, screenshots/151-mo2-disagree.png, screenshots/152-mo2-error.png, screenshots/153-mo2-failed.png, screenshots/154-wizard-6-mo2-imported.png
Demo handlers: A.mo2Open, A.mo2Sel, A.mo2Go, A.mo2Use, A.mo2Cancel

---

Totals: 38 stories (Collections 17, Nexus key 6, Import and export 6, Extras 9; the MO2 import is US-EXTRA-09). See `redesign/features/lists.feature` for the scenarios.
