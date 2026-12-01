# Start: setup wizard, Home, Play, top bar, Start setup again

Source: the clickable demo (`docs/design/demo/index.html`, built from `docs/design/demo/src/`). Checked by `scripts/start.js`. Screens are named by their state in `docs/design/demo/test/run.js`; the references below are `screenshots/NN-<state>.png`.

### US-START-01 First launch and welcome
As a player, I want a short welcome that says what setup will ask, so that I know it is safe to start.
Acceptance:
- First open shows the step bar Welcome, Game, Storage, Engine, TTW, Profile, LOD, Done and the header chip "Setup" (on Welcome; from the Game step on it reads "Setup · step 1 of 8"). The Mods step appears only for a collection profile (US-LISTS-13), then the header counts 9 steps.
- Heading "Let's get New Vegas ready."; lead "A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes."; "About 5 minutes, plus the LOD build if you want it now."
- Only action is "Start" (primary). No Back on this step.
Screens: screenshots/01-wizard-1-welcome.png

### US-START-02 Find the game (found, not found, wrong folder, browse)
As a player, I want setup to look for Fallout: New Vegas and let me point at the folder when it cannot, so that the game check passes.
Acceptance:
- Entering the Game step starts "Looking…" (about 1.5 s); Next is disabled until the game is found.
- Found: status "Found", sub-line shows the folder, and the line "Version 1.4.0.525 · all DLC found" under the rows.
- Not found: status "Not found", row sub "No folder yet", banner "Fallout: New Vegas was not found" with "Pick the folder that holds FalloutNV.exe, usually in your Steam or GOG library." and primary "Browse…".
- Browse… opens "Pick the game folder" with three rows; "Use this folder" stays disabled until a row is picked; Cancel and Escape close it.
- Picking "Downloads" gives status "No game in this folder" and banner "That folder has no FalloutNV.exe"; Next stays disabled.
- Picking "Steam library" gives "Found"; Next enables.
Screens: screenshots/02-wizard-2-game-finding.png, screenshots/03-wizard-2-game-found.png, screenshots/05-wizard-2-game-notfound.png, screenshots/06-wizard-2-game-wrongfolder.png, screenshots/04-scenario-panel.png
Demo handlers: A.findFolder (wfnv), A.pickFolder (wfnv), A.folderSel, A.folderOk, A.dlgClose

### US-START-03 Choose a storage folder
As a player, I want to pick where mods and LOD live and see free space, so that I do not run out mid-setup.
Acceptance:
- Default folder is "D:\RaulsToolbox" with "142 GB free" (status ok). Row text "Storage folder" with path.
- Space bar with note "About 30 GB for mods, LOD and TTW"; the page says "Mods live here, never in the game folder."
- Picking "USB stick" (11 GB) gives status "11 GB free" (warn), banner "Low on space" / "You can go on; TTW and a High LOD may not fit." with "Pick another drive" (secondary). Next stays enabled.
- Picking "Fast drive" clears the banner.
- The picker is titled "Pick a storage folder".
Screens: screenshots/07-wizard-3-storage.png, screenshots/08-wizard-3-storage-low.png
Demo handlers: A.pickFolder (wstore), A.folderSel, A.folderOk, wizEnter

### US-START-04 Install the engine (and retry after failure)
As a player, I want the engine installed from inside setup, with progress and a retry, so that the game can run.
Acceptance:
- Row "Engine 0.24.0", sub "Runs the game · script extenders built in · 182 MB", status "Not installed", button "Install engine".
- Progress card labels "Downloading", then "Checking the download", then "Unpacking" (by thirds), with percent in the row (for example "46 %"). Job about 4.2 s. Next disabled while running; footer "Working…".
- Done: status "Installed", Next enabled.
- Failure (download fails at 40 %): status "Download failed", banner "The download stopped" / "Check your connection, then try again.", button "Try again" replaces "Install engine".
- Retry that succeeds gives "Installed".
Screens: screenshots/09-wizard-4-engine.png, screenshots/10-wizard-4-engine-installing.png
Demo handlers: A.wizEngine, scen "dl"

### US-START-05 Tale of Two Wastelands: now, later, or skip
As a player, I want to install TTW now, or skip it and install it later from Installed, so that setup does not force an optional add-on.
Acceptance:
- Heading "Tale of Two Wastelands" with tag "Optional"; "Plays Fallout 3 inside New Vegas. You can install it later from Installed."
- Rows "Fallout 3" (found from the library, or "Not found" with Browse… and Find) and "TTW installer file" with the path of the file (for example "C:\Users\Player\Downloads\TTW_3.4.0.mpi", status "Found").
- Undecided buttons: "Skip for now" (ghost) and "Install TTW" (secondary, disabled until Fallout 3 is found, the installer file is found and there is room). Next disabled until decided.
- "Install TTW" runs about 6 s with progress labels "Checking the Fallout 3 files", "Converting sound", "Building archives", "Patching plugins"; banner "TTW 3.4 installed" / "It shows in Installed, pinned at the top."
- "Skip for now" gives banner "Skipped" / "Installed shows TTW as Not installed, with an Install button." and "Install TTW instead" (ghost) to undo. Next enabled.
- Fallout 3 missing: status "Not found", Install TTW disabled; Browse… then picking "Steam library" makes it "Found". The picker is titled "Pick the Fallout 3 folder".
- The TTW installer file: the row shows the path and "Found" when the file is in Downloads; Browse… opens "Pick the TTW installer file"; Find looks in Downloads. When it is not there the status reads "Not found", Browse… and Find are shown and "Install TTW" stays disabled. Find shows "Looking…", then "Watching Downloads" with the sub line "Waiting for the file" for about 6 s; when the file arrives the row says "Found" and the toast reads "TTW_3.4.0.mpi arrived in your Downloads".
- Less than 25 GB free: the banner "Not enough space for TTW" says TTW requires 25 GB and gives the free space of the storage folder, with "Install TTW" disabled and "Skip for now" still there.
Screens: screenshots/11-wizard-5-ttw.png, screenshots/12-wizard-5-ttw-installing.png, screenshots/13-wizard-5-ttw-added.png
Demo handlers: A.wizTtw (add, skip, undo), A.findFolder (wfo3), A.pickFolder (wfo3), A.ttwFind, scen "fo3", scen "ttwFile", ttwRoom (TTW_GB 25)

### US-START-06 Pick a starting profile
As a player, I want starting setups to choose from, so that I begin with a setup that suits me.
Acceptance:
- Cards (radio group) with the note "A profile is a whole setup: mods, load order, settings and LOD. Switch any time from the top bar.":
  - Vanilla+ "Tested stable", "The base game with fixes and a few light touches.", "6 mods enabled".
  - Beautiful "Tested stable", "Textures, light and weather turned up.", "10 mods enabled" (default).
  - Hardcore "Both wastelands, tougher rules, fewer caps.", "7 mods enabled · uses TTW" (plus ", install it later" when TTW is not installed), not tested.
  - Empty "Every mod disabled. Build your own setup.", "0 mods enabled".
  - Beautiful is the Beautiful collection ("332 mods enabled · requires TTW"): the Mods step installs it (US-LISTS-13). Vanilla+ and Hardcore get the same Mods step with their own mods.
  - Import a collection "Start from a TOML file. You see it before anything changes.", "From a file". Choosing it opens the import after setup (US-IMPORT-01).
- Choosing a card sets aria-checked on it. Next is always enabled.
- Below the cards, banner "Coming from Mod Organizer 2?" with "Import a profile…" (MO2 import: US-EXTRA-09). After an MO2 import the banner reads "<profile>, from Mod Organizer 2" with "Change".
Screens: screenshots/14-wizard-6-profile.png, screenshots/90-wizard-6-profile-with-lists.png, screenshots/147-wizard-6-mo2-link.png
Demo handlers: A.wizProf, wizEnter

### US-START-07 First LOD: quality, build now or later
As a player, I want to pick LOD quality and build it now or later, so that distant terrain is set up without blocking me.
Acceptance:
- Heading "First LOD"; "LOD is what you see in the distance. Build it now, or later from the LOD page."
- Quality segment Performance / Balanced / High with the note under it. Default follows the profile: Vanilla+ Balanced, Beautiful High, Hardcore Performance, Empty High.
- Before a decision: "About N min · X GB" and buttons "Later" (ghost) and "Build now" (secondary, play icon). Next disabled.
- "Build now" runs about 6 s with labels "Reading your mods", "Terrain", "Objects", "Trees", "Packing"; then "Built".
- "Later" gives "Later · shows as Not built" and "Build now instead" (ghost, undo). Next enabled.
- While collection mods are still to install, the step says "Later: finish the mods first" and offers no decision (US-START-18).
Screens: screenshots/NN-wizard-7-lod.png, screenshots/NN-wizard-7-lod-building.png
Demo handlers: A.wizQ, A.wizFar (build, later, undo)

### US-START-08 Finish setup into Home
As a player, I want a summary and one button into Home, so that I can start playing.
Acceptance:
- Heading "You're set." with "Press Play any time. Raul checks your setup first."
- Summary rows: Fallout: New Vegas (Found), Toolbox storage (free GB, warn if under 20), Engine (0.24.0), Tale of Two Wastelands (Installed / Not installed), Profile (chip), LOD (Built / Not built).
- Buttons "Back" and "Go to Home" (primary).
- Finish lands on Home. No toast is shown. An empty profile is saved as "My profile".
Screens: screenshots/17-wizard-8-done.png, screenshots/18-home-after-setup.png, screenshots/88-home-skipped-ttw-later-far.png
Demo handlers: A.wizFinish

### US-START-09 Setup stage kept after reload
As a player, I want a reload to bring me back to the step I was on, so that I do not repeat finished steps.
Acceptance:
- Reload on the Game step shows "Setup · step 2 of 8" again.
- Reload while the engine install runs keeps the step (4) but drops the running job: the engine row shows "Not installed" again and no message says why.
- Finished choices stay (storage, TTW, profile decisions).
Screens: screenshots/10-wizard-4-engine-installing.png (reload check)
Demo handlers: store.save / store.load, wizEnter

### US-START-10 Home stability banner
As a player, I want to see when the current version has not been tested and act on it, so that I know whether it is safe.
Acceptance:
- Shown when the current version has no stability test. Title "This version hasn't been tested yet."; sub "A 20-minute test checks these mods in this order."
- Three buttons when a passed earlier version exists: "Not now" (ghost), "Revert to last stable version" (secondary), "Run stability test" (primary). Without an earlier passing version, two buttons.
- "Not now" hides it for this version; it stays hidden after reload until the version changes.
- "Revert to last stable version" opens "Revert to <version name>?" with the body "Mods and order become “…” again. Other versions stay in the list." and buttons Cancel and Revert.
- "Run stability test" opens Stability tests and starts a 9 s job; banner text on Home becomes "Stability test running · NN %" with "Show test". On pass, toast "Stability test passed. This setup is now Tested stable" and the banner goes.
- Vanilla+ shows no banner on a fresh setup. Beautiful shows the banner on a fresh setup although its card says "Tested stable" (demo inconsistency, see the report); it goes once a stability test passes.
Screens: screenshots/18-home-after-setup.png (banner, Hardcore), screenshots/NN-stability-running.png, screenshots/NN-stability-passed.png
Demo handlers: A.recDismiss, A.vRevertStable, A.stabGo, A.stabShow

### US-START-11 Home status card, version and checks
As a player, I want a clear status, the version I am on, and one row per part of my setup, each taking me to its fix, so that I can act from Home.
Acceptance:
- Header status: "Ready to play", "Ready, with warnings" or "Needs attention". Big line: "All set. Go on, the Mojave’s waiting." / "Play shows them before it starts" / "Play checks first and shows the fix".
- Status card right column: Version (version name and its stable chip), Last played ("Not yet" or "Today · N min"), Playtime ("0 h" or total).
- Section "Checks" (shown in capitals) with rows for Fallout: New Vegas (Settings), Tale of Two Wastelands (Installed), Mods (Installed), Load order (Load order) and LOD (LOD). Storage (Settings), Engine (System) and "Mods not complete" (Collections) appear only when they need attention. The stability check is not a row: it is the banner and Play.
- Row click (whole row, Enter opens) goes to its page.
Screens: screenshots/18-home-after-setup.png, screenshots/20-home-beautiful.png
Demo handlers: A.nav, ROWNAV map

### US-START-12 Home after skipping optional steps
As a player who skipped TTW and LOD, I want Home to show what is still open, so that I know what to do later.
Acceptance:
- Empty profile, TTW skipped, LOD later: status "Ready, with warnings"; Checks rows "Tale of Two Wastelands" "Not installed" and "LOD" "Not built"; Playtime "0 h", Last played "Not yet".
- No whole-setup skip exists: the wizard covers the window until "Go to Home".
Screens: screenshots/88-home-skipped-ttw-later-far.png
Demo handlers: A.wizFinish

### US-START-13 Play with checks: pass, warnings, cancel, Play anyway
As a player, I want Play to check my setup first and warn me, so that I do not start a broken game by accident.
Acceptance:
- Play runs 8 checks in order (game, storage, engine, TTW, mods, load order, LOD, version), about 380 ms each; 9 when a collection's mods are still to install (US-START-18). Top button "Checking n/8" (disabled); status "Checking before play"; big line "Checking this profile" with "Check n of 8"; progress bar; Cancel.
- Cancel stops the checks and returns to the normal Home.
- With warnings: status "Ready, with warnings", the card "Before you play: N warnings" with rows, each with its tag and a fix button (for example "Install TTW…", "Sort…", "Build LOD", "Run stability test", "Revert to last stable version"); the card has the button "Cancel" only. The top bar shows "Play anyway" (primary) and starts the game.
- No warnings: goes straight to "Starting…" (top button), then "Starting the game" / "Loading your mods" for 1.5 s, then Playing.
Screens: screenshots/21-play-checking.png, screenshots/22-play-result-beautiful.png
Demo handlers: A.play, A.playCancel, A.playAnyway, startGame, checks()

### US-START-14 Play stopped by a failed check
As a player, I want a failed check to stop Play with the fix on the same card, so that I can repair it and try again.
Acceptance:
- Engine damaged: status "Play stopped by a check", card "Play stopped: 1 check failed", row "Engine" with tag "3 engine files changed", buttons "Copy details" (ghost) and "Repair engine" (primary). Repair runs about 3 s, then toast "Engine repaired".
- Game missing: row "Fallout: New Vegas" with "Game folder not found", fix "Find the game…" opens "Pick the game folder".
- Top bar New Vegas chip shows "Not found" tag.
Screens: screenshots/25-play-failed.png
Demo handlers: A.play, A.repairEngine, A.pickFolder (fnv), scen "engine", scen "game"

### US-START-15 Running, Stop and playtime
As a player, I want to see the game running, stop it, and see my playtime, so that I know how long I played.
Acceptance:
- Playing: top button "Stop · N s" (secondary), footer "Playing · {profile} · N s", Home status "Playing", big line "Playing" with profile and time.
- Stop: toast "Played N s. Added to your playtime"; Home shows Last played "Today · N s" and Playtime "N s".
- N is the elapsed time in seconds. (The earlier demo wrote seconds as minutes; it now shows seconds.)
Screens: screenshots/23-play-running.png, screenshots/24-home-after-play.png
Demo handlers: A.stopGame, U.run

### US-START-16 Top bar from Home
As a player, I want the top bar to show game, engine and profile and give quick access to search and Play, so that I can jump anywhere from Home.
Acceptance:
- Chips: "New Vegas" (opens Settings; "Not found" tag when the game is missing), "Engine 0.24.0" (opens System), "Profile {name} ⌄" (opens profile menu).
- Profile menu: heading "Profiles", one row per profile (the active one has a check; a profile that is not tested says "not tested"), then "New profile…", "Duplicate “{name}”…", "Rename “{name}”…", "Delete “{name}”…" (danger, disabled when it is the only profile or while playing). Escape closes. Switching changes Home to the other profile (its name in the top bar, its own version and checks) and shows no toast.
- "Search or go to…" with "Ctrl K" opens the search dialog (heading "Search", a field, then Home, Installed, Collections, … and actions); Escape closes it; Ctrl K opens it from Home.
- "Play" (primary) is replaced by "Stop · N s" while running. Play and the profile switcher live only in the top bar.
Screens: screenshots/19-profile-menu.png, screenshots/85-palette.png, screenshots/20-home-beautiful.png
Demo handlers: A.profMenu, A.profSwitch, A.palette, A.play, A.stopGame

### US-START-17 Settings: Start setup again
As a player, I want to start setup over on purpose, with a clear warning, so that I can redo it cleanly.
Acceptance:
- Settings > Advanced (collapsed by default) > row "Start setup again" with text "Forgets every choice and profile change, then runs setup from the start." and button "Start setup again…" (danger).
- Dialog "Start setup again?" with "Raul’s Toolbox forgets every choice, profile change and test result, then runs setup from the start. Your game folder is not touched." Cancel keeps everything; "Start setup again" (danger) resets and shows the wizard at step 1 "Let's get New Vegas ready.".
Screens: screenshots/87-reset-to-wizard.png
Demo handlers: A.resetAll, A.doReset, A.secS (adv)

### US-START-18 Finish setup with the collection's mods still to install
As a player who chose a collection profile, I want to finish setup before its mods are in, so that I can get them later from Collections.
Acceptance:
- On the Mods step, "Skip for now" (ghost) moves on to LOD while the header keeps counting the Mods step. The LOD step says "Later: finish the mods first" with "LOD is built from your mods. N mods still to install. You can build it from the LOD page." and "Next" is enabled; no build decision is asked.
- The Done summary shows Profile "Beautiful" and LOD "Not built".
- Home is "Ready, with warnings"; the Checks row "Mods not complete" reads "N mods missing" and opens Collections with the profile's plan (US-LISTS-02). Play checks it as one more item.
Screens: screenshots/NN-wizard-7-lod.png, screenshots/62-home-missing-master.png
Demo handlers: A.wizModsLater, wizModsLeft, modslater check

### US-START-19 A default setup gives the Beautiful profile the whole collection
As a player who finishes setup with the Beautiful profile, I want all of the Beautiful collection in it, so that I start with the complete setup.
Acceptance:
- After Finish with the profile Beautiful and no mods left, the profile Beautiful holds the mods of the Beautiful collection, all enabled, grouped as the collection is, with only the first group open.
- The profile holds the collection's Nexus, web and by-hand mods (329 of the 332; the TTW row is built from the player's files, and the generated LOD and the add-on are made separately).
Screens: screenshots/20-home-beautiful.png
Demo handlers: seedBeautiful, wizFinish

---

Totals: 19 stories (Start 19). See `redesign/features/start.feature` for one scenario per story.
