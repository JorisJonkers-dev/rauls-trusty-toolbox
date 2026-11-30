# User stories: pages (Load order, LOD, Install TTW, System, Doctor, Settings)

Source of truth: `../design/demo/src/pages.js`, `actions.js`, `core.js` (checks, farState, jobs), `extras.js` (LOD settings
advanced part), `overlays.js` (dialogs). Gherkin: `redesign/features/pages.feature`.
Game settings (US-GAME-…) are in `game-settings.md`; Versions and profiles (US-VERS-…) in `versions.md`.

Shared setup used by every story: the demo's first-run wizard is run once, so the state is the profile Hardcore
(7 of 344 mods enabled, TTW installed). Where a story needs TTW not installed or a LOD that is not built, it says so.
Screens marked (new) are not captured yet.

---

## Load order

### US-PAGES-01 See the load order status and what needs fixing
As a modder, I want to see on Load order how many plugins are out of order and whether any master is missing, so that I know what to fix before I play.
Acceptance:
- The header status reads "<n> plugins · <n> enabled · <n> out of order · untested change" (the untested part only when the setup is not tested).
- The sidebar badge on "Load order" is the sum of missing masters, out-of-order plugins and the untested change, with the tooltip "4 out of order, untested change".
- Sections "BASE GAME" (always enabled) and "TALE OF TWO WASTELANDS" (with TTW) and "YOUR PLUGINS" are shown.
- An out-of-order plugin is tagged "Out of order".
Screens: 01-load-status (new)
Demo handlers: PAGES.load, sortMoves, sideHTML

### US-PAGES-02 Search plugins
As a modder, I want to search plugins by file or mod name, so that I find one plugin quickly.
Acceptance:
- "Search plugins" filters the list as I type; the match is on the file name or the mod name.
- No hit shows "No plugins match.".
- Clearing the box shows every plugin again.
Screens: 02-load-search (new)
Demo handlers: IN.lq

### US-PAGES-03 Show only out-of-order plugins
As a modder, I want to show only the plugins that are out of order.
Acceptance:
- The filter chips read "All <n>" and "Out of order <n>".
- "Out of order" lists only the out-of-order plugins; "All" brings all back.
Screens: 03-load-out-of-order (new)
Demo handlers: A.lfilt (seg "Filter plugins")

### US-PAGES-04 Turn a plugin off and undo it from the page header
As a modder, I want to switch a plugin off and take the change back, so that I can test a plugin without losing the order.
Acceptance:
- Clicking a plugin's checkbox changes it between "<file> enabled" and "<file> disabled" in the checkbox label.
- No toast is shown. The header action bar shows "Undo" and the plugin is back when it is pressed.
Screens: 04-plugin-off (new), 05-undo-header (new)
Demo handlers: A.plugToggle, A.undo

### US-PAGES-05 Preview a sort and cancel it
As a modder, I want to see what LOOT's sorting rules would move before I apply it.
Acceptance:
- "Sort…" changes the bar to "Cancel" and "Apply <n> moves" (or "Nothing to move" when nothing moves).
- The card "The <n> moves" lists each moved plugin with "Up N" or "Down N", and "Every plugin is where LOOT’s sorting rules want it." when nothing moves.
- "A restore point is made first, and Undo stays after." is shown under the card.
- "Cancel" removes the preview; no toast is shown.
Screens: 06-sort-preview (new), 07-sort-cancelled (new)
Demo handlers: A.sortGo, A.sortCancel, sortMoves

### US-PAGES-06 Apply a sort
As a modder, I want to apply the previewed sort and see that it is not yet a version.
Acceptance:
- "Apply <n> moves" moves the plugins; the header reads "… · sorted · untested change".
- The changes bar "You have unsaved changes" appears with "View changes" (see versions).
- The "Load order" sidebar badge shows the untested change.
Screens: 08-sort-applied (new)
Demo handlers: A.sortApply

### US-PAGES-07 Move a plugin with Alt+Down
As a modder, I want to move a plugin from the keyboard.
Acceptance:
- With the plugin's name focused, Alt+Down moves it one place down and keeps the focus on it.
Screens: 09-plugin-moved (new)
Demo handlers: movePlugin

### US-PAGES-08 Switch profile from the top bar
As a player with several profiles, I want to switch from the top bar, so that the whole setup changes at once.
Acceptance:
- The top bar's "Profile <name>" button opens the menu with the heading "Profiles", one item per profile (a profile whose setup is not tested is marked "not tested") and "New profile…", "Duplicate “<name>”…", "Rename “<name>”…" and "Delete “<name>”…".
- Choosing a profile makes it the active one (no toast); the top bar shows its name and the page stays open.
- Escape closes the menu.
Screens: 10-profile-menu (new), 11-profile-switched (new)
Demo handlers: A.profMenu, A.profSwitch

---

## LOD

### US-PAGES-09 See whether LOD is built and current
As a player, I want to know whether distant land is built for this profile, so that I do not play with flat far land.
Acceptance:
- "Up to date" with "Matches your <n> enabled mods." when the LOD matches; the facts row shows "Built <when>", the size "1.1 GB" and the quality.
- "Not built" with "Far away looks flat until you build it." and the button "Build LOD" when none exists; the sidebar shows the badge "LOD not built".
- The LOD sidebar badge is hidden when the LOD is up to date.
Screens: 12-lod-up-to-date (new), 13-lod-not-built (new)
Demo handlers: PAGES.far, farState, sideHTML (bdg.far)

### US-PAGES-10 Build LOD with progress
As a player, I want to build the LOD with progress, so that I can see how long it takes.
Acceptance:
- "Build LOD" shows "Building · <n> %", a stage ("Reading your mods", "Terrain", "Objects", "Trees" or "Packing"), "step <n> of 5" and "about <n> min left".
- The action bar shows "Cancel…".
- When the build finishes the toast "LOD for <profile> is ready" appears and the status reads "Up to date".
Screens: 14-lod-building (new), 15-lod-ready (new)
Demo handlers: A.farBuild, job('far:…')

### US-PAGES-11 Stop a LOD build after confirming
As a player, I want a LOD build to stop only when I say so.
Acceptance:
- "Cancel…" opens "Stop the LOD build?" with "The LOD you had stays in place." and the buttons "Cancel" and "Stop build".
- "Stop build" stops the build with no toast; the LOD you had stays.
Screens: 16-lod-stop-ask (new)
Demo handlers: A.farCancel, A.doFarCancel

### US-PAGES-12 LOD goes out of date after a quality or mod change
As a player, I want to see when the LOD no longer matches what I play.
Acceptance:
- Choosing another quality shows "Out of date" with "Quality changed since the last build."
- Enabling or disabling a mod shows "Out of date" with "Mods changed since the last build."
- The sidebar badge reads "LOD out of date".
Screens: 17-lod-stale-quality (new), 18-lod-stale-mods (new)
Demo handlers: farState, sideHTML

### US-PAGES-13 Choose a quality preset
As a player, I want to choose a quality and read what it means.
Acceptance:
- The "LOD quality" segment has "Performance", "Balanced" and "High"; the help text changes with the choice ("Smaller textures, nearer distance, sparse trees.", "Matches the game’s own LOD.", "Sharper textures, farther, denser trees.").
- The size and time next to it update ("<n> GB · about <n> min").
Screens: 19-lod-quality (new)
Demo handlers: A.farQ

### US-PAGES-14 Fine-tune each control and reset
As a player, I want to change the LOD values one by one and go back to the quality's values.
Acceptance:
- "Fine-tune" opens "LOD settings" with the sections "FINE-TUNE" (texture size 256/512/1024, distance 1 to 5 with its name, tree density Sparse/Normal/Dense, far desert plants on or off) and "ADVANCED SETTINGS".
- Changing a value shows the tag "Custom" on the LOD page after "Done".
- "Restore defaults" opens "Restore the default LOD settings?" listing the values that change; the confirm button is "Restore defaults". The button is disabled when nothing differs from the quality.
Screens: 20-lod-settings (new), 21-lod-restore-ask (new)
Demo handlers: PAGES.farset, A.fineReset, A.doFineReset

### US-PAGES-15 Open LOD details
As a player, I want to see what the LOD was built from.
Acceptance:
- "Details" lists "Profile", "Built", "Size", "Worlds" ("Mojave Wasteland and the DLC worlds", plus "the Capital Wasteland" with TTW), "Mods in it" and, for a built LOD, "Built from" with the plugin count, quality and the generator version.
Screens: 22-lod-details (new)
Demo handlers: sec details

### US-PAGES-35 LOD is managed from Installed
As a player, I want to open the generated LOD on Installed.
Acceptance:
- The LOD page button "Manage in Installed" opens the Installed page, with the "GENERATED LOD" group open and the generated LOD row open.
Screens: 23-lod-manage (new)
Demo handlers: A.lodManage

### US-PAGES-33 Advanced LOD settings behind a warning
As a player, I want the advanced LOD settings locked behind a warning, so that I do not break distant land by accident.
Acceptance:
- "ADVANCED SETTINGS" is folded at first. Unfolded, it shows the warning "These settings change how distant land is built." with "Wrong values can leave distant land missing, slow or broken in the game." and "Restore defaults undoes every change on this page."
- The advanced settings (worlds, terrain, land textures, water, objects, trees and more) are locked until the box "I understand that wrong values can leave distant land missing, slow or broken." is ticked.
- Ticked, they can be changed. "Restore defaults" and "Undo restore" bring the values back.
Screens: 24-lod-advanced-locked (new), 25-lod-advanced-open (new)
Demo handlers: lodAdvancedHTML, lodAdvHooks, A.fineUndo

---

## Install Tale of Two Wastelands (TTW flow)

### US-PAGES-16 Start TTW from Installed and see Fallout 3 found
As a player who skipped TTW in setup, I want to add it from Installed, and see whether Fallout 3 is found.
Acceptance:
- The TTW group on Installed shows "Not installed" and "Install…".
- "Install…" opens "Install Tale of Two Wastelands" at "Step 1 of 4" with the steps "Fallout 3", "TTW file", "Install" and "Done".
- When Fallout 3 is found, the step reads "Found" and "Next: TTW file" is enabled.
Screens: 26-ttw-step1 (new)
Demo handlers: A.ttwStart, PAGES.ttw

### US-PAGES-17 Fallout 3 not found: Find, then Browse
As a player whose Fallout 3 is not where the Toolbox looks, I want to find it or pick the folder.
Acceptance:
- Not found: the row reads "Not found" with "No Fallout 3 folder found" and "Next: TTW file" is disabled; the text says TTW needs Fallout 3 GOTY, Steam and GOG copies both work.
- "Find" searches Steam and GOG libraries; when nothing is found the toast "Fallout 3 not found. Try Browse" appears.
- "Browse…" opens the folder dialog; a folder without Fallout 3 gives "No Fallout 3 in that folder"; the Steam library gives "Found".
Screens: 27-ttw-fo3-not-found (new), 28-ttw-fo3-found (new)
Demo handlers: A.findFolder, A.pickFolder, A.ttwNext

### US-PAGES-18 TTW installer file and the TTW download page
As a player who has the TTW installer, I want the Toolbox to find it or let me pick it.
Acceptance:
- Step "TTW file" shows the row "TTW installer file" with the file name and its folder, and Browse and Find.
- "Get the file" opens the TTW download page: the toast "The TTW download page opened in your browser".
- "Browse…" opens the file browser: the toast "Your file browser opened". "Back" returns to "Step 1 of 4".
Screens: 29-ttw-file-step (new), 30-ttw-file-found (new)
Demo handlers: A.openLink (ttwsite), A.pickFolder (file), A.ttwBack

### US-PAGES-19 Install is blocked on low disk space
As a player with little free space, I want to know before the install starts.
Acceptance:
- Step "Install" shows "Space needed" with "25 GB, only N GB free" in red when space is short, "Takes about 22 min" and "Lands in Installed, pinned at the top".
- The banner "Not enough space" with "Free up space…" and "Change storage"; "Install" is disabled.
Screens: 31-ttw-low-space (new)
Demo handlers: ttwRoom, A.cleanCache, A.pickFolder (store)

### US-PAGES-20 Install TTW with progress, cancel and finish
As a player, I want to watch the TTW install and be told when it is in my mods.
Acceptance:
- "Install" shows a card with a stage ("Checking the Fallout 3 files", "Converting sound", "Building archives", "Patching plugins", "Adding TTW to your mods"), "<n> % · about <n> min left" and the bar.
- "Cancel" stops the install with no toast; the step "Install" is shown again.
- When it finishes: the banner "Tale of Two Wastelands <version> is in your mods" ("Enable or disable it per profile in Installed."), the toast "Tale of Two Wastelands installed", and "Done" returns to "Installed".
Screens: 32-ttw-installing (new), 33-ttw-added (new)
Demo handlers: A.ttwInstall, A.cancelJob, A.ttwClose

---

## System

### US-PAGES-21 Check for updates when System opens
As a player, I want System to check for updates when I open it, at most once every 5 minutes.
Acceptance:
- Opening System shows "Checking for updates…" with an indeterminate bar.
- When the check ends the header reads "Update available" followed by "Checked just now", and the "System" sidebar item shows an up arrow.
- Check again is always offered in the action bar.
Screens: 34-system-checking (new), 35-system-update-available (new)
Demo handlers: A.checkUpdates, autoCheck

### US-PAGES-22 See what an update changes, per part
As a player, I want to see what the Toolbox and the engine get.
Acceptance:
- The banner reads "Update available" and "Raul's Toolbox <new> and engine <new> are ready" (only the parts that have an update are named).
- The group "TOOLBOX AND ENGINE" has one row for "Raul's Toolbox" ("This app") and one for "Engine" ("Runs the game"), each showing "<current> → <new>" or the current version.
- Clicking a row opens its version list; the new version shows "With the update" and each change is tagged "Feature" or "Fix".
Screens: 36-system-whats-new (new)
Demo handlers: parts(), vopen

### US-PAGES-23 Update Raul's Toolbox with progress
As a player, I want the Toolbox update to show its stages and say that it is done.
Acceptance:
- "Update to <new>" on the Toolbox row starts the update; the banner reads "Updating to <new> · <n> %" with a stage ("Downloading", "Checking the download", "Installing the parts", "Restarting Raul’s Toolbox").
- The action bar shows "Cancel" while it runs.
- When it finishes the toast "Updated to Raul's Toolbox <new>" and the banner "Updated to <new>" with the old version kept ("<old> is kept, so you can go back.").
Screens: 37-system-updating (new), 38-system-updated (new)
Demo handlers: A.update, job('update')

### US-PAGES-24 Update fails, then retry works
As a player on a flaky connection, I want to see the failure and retry.
Acceptance:
- A failed download shows the alert "The download stopped" with "The server didn't answer. Your current version is untouched." and the action "Try again".
- "Try again" after the download works shows "Updated to <new>".
Screens: 39-system-update-failed (new)
Demo handlers: A.update (failAt), U.updErr

### US-PAGES-25 Use or remove an engine build, with confirm
As a player who keeps older engines, I want to choose which one runs the game.
Acceptance:
- "Engine builds" lists each build; the one in use shows "In use", others "Use this build…" and "Remove…".
- "Use this build…" asks "Use engine <v>?" with the text "The game runs on <v> from the next start. You can switch back here." and the button "Use <v>".
- "Remove…" asks "Remove engine <v>?" with "You can’t switch back to it after this." and the button "Remove".
Screens: 40-engine-builds (new), 41-engine-use-ask (new)
Demo handlers: A.useBuild, A.doUseBuild, A.removeBuild, A.doRemoveBuild

### US-PAGES-26 Update the LOOT sorting rules
As a player, I want the sorting rules for plugins updated.
Acceptance:
- The section "LOOT sorting rules" says "Updated <when>" and "Update LOOT rules"; the row says "Used by Sort on Load order".
- While it runs a progress bar replaces the button and the header reads "Updating…".
- When it finishes the toast "LOOT rules updated: <n> new messages" appears.
Screens: 42-loot-rules (new)
Demo handlers: A.mlUpdate

### US-PAGES-34 Update the engine on its own
As a player, I want to update the engine without the Toolbox.
Acceptance:
- The Engine row has "Update to <new>" when a newer engine exists; "Dev build" is tagged for a dev build.
- The banner reads "Updating the engine to <new> · <n> %" with stages and "The game keeps running on <old> until the next start."
- The toast "Engine <new> will run the game from the next start. <old> is kept" appears; the Toolbox version is unchanged.
- "Go back to <old>…" asks "Go back to engine <old>?" and "Go back" puts the old engine back.
Screens: 43-engine-update (new), 44-engine-go-back-ask (new)
Demo handlers: A.engUpdate, A.engBack, A.doEngBack

---

## Doctor

### US-PAGES-27 Run the checks and read the results
As a player, I want one place that checks the setup.
Acceptance:
- Before a run the header reads "Not run yet" and the action is "Run all checks".
- While it runs the header reads "Checking <n> of 12" and the action is "Cancel".
- After the run the header shows the counts ("2 warnings") and "Ran <when> · <profile>"; the action is "Run all checks again".
- The groups are "GAME AND STORAGE", "ENGINE AND TOOLBOX", "MODS AND PLUGINS" and "THIS PROFILE"; a group folds on its heading.
Screens: 45-doctor-not-run (new), 46-doctor-running (new), 47-doctor-done (new)
Demo handlers: PAGES.doctor, A.docRun, A.docFold

### US-PAGES-28 Repair a damaged engine from Doctor
As a player whose engine files changed, I want to repair it from the check that found it.
Acceptance:
- The row "Engine" reads "Damaged" with the reason and the button "Repair engine".
- "Repair engine" shows the toast "Engine repaired"; the row reads "<version> · OK".
Screens: 48-doctor-damaged (new)
Demo handlers: A.repairEngine

---

## Settings

### US-PAGES-30 Storage folder and download cache
As a player, I want to see where mods and LOD live and clean the download cache.
Acceptance:
- "Storage folder" shows the path and "Mods, LOD and backups live here" with the free space; when space is low the text is "<n> GB free, low on space".
- "Clean up…" under "Download cache" asks "Clean up the download cache?" with the button "Clean up"; afterwards the cache is empty, with no toast.
- With nothing to clean, "Clean up…" is disabled.
Screens: 49-settings-storage (new), 50-cache-ask (new)
Demo handlers: A.cleanCache, A.doClean

### US-PAGES-31 Appearance switches apply at once
As a player who needs calmer or stronger visuals, I want the switches to apply at once.
Acceptance:
- The section "APPEARANCE" (folded at first) has "Reduce motion", "High contrast" and "Larger text", each a switch.
- Each switch applies at once and saves.
Screens: 51-settings-appearance (new)
Demo handlers: A.gset

### US-PAGES-32 Updates setting, TTW row and start setup again
As a player, I want the update check setting, the TTW row and a way to start over.
Acceptance:
- The "UPDATES" section (folded at first) has "Check for updates when System opens" with "At most once every 5 minutes." and "Engine channel" (Stable or Rolling).
- The row "Tale of Two Wastelands" reads "Installed" with "Show in Installed" (or "Not installed" with "Install…", which opens the TTW flow at "Step 1 of 4").
- "Start setup again…" asks "Start setup again?"; "Cancel" changes nothing.
Screens: 52-settings-updates (new)
Demo handlers: A.nav('mods'), A.ttwStart, A.resetAll

---

## Game settings

The Game settings page moved out of Settings; its stories are US-GAME-01 to US-GAME-11 in `game-settings.md`.
