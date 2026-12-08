# Raul's Toolbox: functionality inventory

Source of truth: the clickable demo (`../design/demo/index.html`, built from `../design/demo/src/`). This list names every function the
demo shows, grouped by place in the app. Each function has a stable id `F-<AREA>-NN`, the demo handlers that mock it
(`A.<name>` are click or key handlers in `../design/demo/src/actions.js` and the page files; `IN.<name>` are input handlers), the user stories
that describe it (`stories/`, Gherkin in `features/`) and screenshots (`../design/screenshots/` are the design pictures; `screens/<area>/` are the pictures taken while walking each story).

The sidebar has three groups:

- PLAY: Home, Benchmarks, Stability tests, Game settings.
- MODS: Installed, Collections, Versions, Load order, LOD, Side by side.
- SYSTEM: System, Doctor, Settings.

Rules of this file:

- The demo wins. Wording in quotes is the exact text of the demo.
- Words: `enabled` and `disabled` (never on and off), `requires`, `LOOT sorting rules` (never masterlist), `LOD` (never Far view).
- Toasts appear only for background work, errors, effects off screen and undoable removals.
- The profile switcher and Play live only in the top bar.
- `GAP-AUDIT.md` gives the state of the app per id, `TICKETS.md` groups the ids into work.
- Things that look like demo bugs are not copied; they are in `DEMO-BUGS.md` with a decision per item.
- Demo-only scaffolding (scenario panel, example data, drawn pictures) is in Appendix C.
- Ids are never reused. A removed function keeps its id out of the list; the table at the end says where each moved or removed id went.

Areas: SHELL (window, top bar, sidebar, status line, action bar), OVERLAY (toasts, undo, dialogs, menus, palette),
ACCESS (focus, keyboard, display options), SETUP (wizard), HOME, PLAY, MODS (Installed page), INSTALL (install dialog),
LISTS (Collections), NEXUS (the Nexus key and downloads), IMPORT (collection import and export), TEST (Benchmarks, Stability tests,
Side by side), VERS (Versions and saving changes), PROF (profiles), LOAD (Load order), LOD, TTW, SYSTEM, DOCTOR, SETTINGS, GAME (Game settings) and EXTRA (other things raul does; `COMMANDS.md` has every command).

## Shell: window, top bar, sidebar, status line (every page)

### F-SHELL-01 Window

Fixed design size 1280x720 in the demo, scaled down uniformly when the screen is smaller (never above 1). The app must instead use the real window and let the content area grow; the content column keeps the same insets. Title bar (34 px) with app name and Minimise, Maximise, Close. Decision in DEMO-BUGS shell 3.

- Demo handlers: `A.noop`, `A.quitAsk`
- Stories: US-SHELL-12
- Screenshots: `screens/shell/21-viewport-1920.png`

### F-SHELL-02 Top bar

Brand, chip "New Vegas" (opens Settings, red "Not found" tag when the game is missing), engine chip with live build (opens System), profile pill with menu, search button "Search or go to…" with Ctrl K hint (a button that opens the palette, not a field), Play button. The profile pill and Play appear only here.

- Demo handlers: `A.nav`, `A.profMenu`, `A.palette`, `A.play`
- Stories: US-START-16, US-SHELL-01
- Screenshots: `../design/screenshots/NN-home-after-setup.png`, `screens/shell/01-walk-home.png`

### F-SHELL-03 Play button states

"Play" with tooltip "Checks your setup, then starts the game"; "Checking N/M" while busy; "Starting…"; "Stop · mm:ss" while the game runs.

- Demo handlers: `A.play`, `A.stopGame`
- Stories: US-START-13, US-START-15, US-START-16
- Screenshots: `../design/screenshots/NN-play-checking.png`, `../design/screenshots/NN-play-running.png`

### F-SHELL-04 Sidebar

Three groups: PLAY (Home, Benchmarks, Stability tests, Game settings), MODS (Installed, Collections, Versions, Load order, LOD, Side by side) and SYSTEM (System, Doctor, Settings). 216 px wide, items 42 px high. Active item uses the raised fill and an accent icon. LOD stays lit on LOD settings; Installed stays lit on the TTW flow. One Tab stop per item; Enter opens.

- Demo handlers: `A.nav`
- Stories: US-SHELL-01
- Screenshots: `../design/screenshots/NN-home-after-setup.png`, `screens/shell/01-walk-home.png`

### F-SHELL-05 Sidebar badges

Counts with colour. Installed: mods with a missing master plus TTW not installed while the profile uses it (red with a missing master, else orange). Load order: missing masters + plugins out of order + the untested-change flag (red when a master is missing, else orange). LOD: 1 when not built or out of date (orange). System: icon-only badge "Update available" (blue, no number). Doctor: failures or warnings, only after a Doctor run. Tooltips list each reason. Badges are pure functions of state and clear when the cause is fixed.

- Demo handlers: `A.nav`
- Stories: US-SHELL-14, US-MODS-21
- Screenshots: `../design/screenshots/NN-load-missing-master.png`

### F-SHELL-06 Status line

32 px footer: state dot and text. "Ready"; "Setup"/"Working…" in the wizard; "Playing · profile · time"; "<job> · N %" with a pulsing dot, plus "· N more" with several jobs. Folder searches do not show. Shortcuts button with ? hint on the right.

- Demo handlers: `A.shortcuts`
- Stories: US-SHELL-03
- Screenshots: `screens/shell/09-shortcuts-sheet.png`

### F-SHELL-07 Page header

Icon tile, title, one status phrase (for example "329 of 344 enabled" on Installed, "10 plugins · 10 enabled" on Load order). The header holds no profile pill and no page buttons. Page actions live in the floating action bar (F-SHELL-08) or in the page body.

- Demo handlers: `A.nav`
- Stories: US-PAGES-08, US-SHELL-13
- Screenshots: `../design/screenshots/NN-mods-list.png`

### F-SHELL-08 Floating action bar

Pill at the bottom right (20 px from the right, 14 px from the bottom of the content), 48 px high, equal 36 px buttons, primary rightmost, floats over content; content has 84 px bottom padding. Per page: Installed (Undo, New group, Install mod…), Collections (Export profile…, Add from Nexus…, Import collection… on the list; Enable all for <profile>, Install on a collection), Load order (Undo, Sort… or Cancel and Apply), LOD (Fine-tune, Build or Rebuild LOD), LOD settings (Restore defaults, Done), Doctor (Run all checks), Side by side (Take pictures), TTW and wizard (Back, Next). Home, Settings, System and Game settings have none of their own (Game settings shows the unsaved bar, F-GAME-08).

- Demo handlers: `A.undo`, `A.sortGo`
- Stories: US-SHELL-09
- Screenshots: `../design/screenshots/NN-mods-list.png`, `screens/shell/14-abar-mods.png`

### F-SHELL-09 Reduced overlap of last row

The last row of every list scrolls clear of the action bar.

- Demo handlers: none (rendering only)
- Stories: US-SHELL-09
- Screenshots: `screens/shell/14-abar-mods.png`

### F-SHELL-10 Sidebar, top bar and wizard chrome

In the wizard the top bar is brand plus "Setup · step N of M" only, where N and M count the steps after Welcome (seven, or eight when the profile has mods: Vanilla+, Beautiful, Hardcore or an imported collection). Welcome shows "Setup" alone and no stepper; the stepper labels every step under its node (a check when finished, the number otherwise, the current step in a ring with a bold name) and its connectors run between node centres. No sidebar, search or Play. Ctrl K and ? work only after setup is finished.

- Demo handlers: `A.wizNext`
- Stories: US-START-01
- Screenshots: `../design/screenshots/NN-wizard-1-welcome.png`


## Feedback and overlays

### F-OVERLAY-01 Toasts

Fixed 440 px, centred, 40 px above the window bottom, 52 px high, radius 14. Text, optional Undo button, 32 px Dismiss X on the right. At most 2 shown (oldest dropped). Plain toast 3.5 s, with Undo 5 s. Hidden while a dialog is open (timers keep running). Entrance "pop" 0.18 s.

Toasts are shown only for background work, errors, effects off screen and undoable removals. The Game settings "Save changes" action still raises a toast in the demo (DEMO-BUGS games 1).

- Demo handlers: `A.toastX`, `A.undo`
- Stories: US-SHELL-07
- Screenshots: `screens/shell/13-toast-undo.png`

### F-OVERLAY-02 Undo

Per profile, 30 deep, cleared by a revert. Reachable from the toast and from the Undo button in the Installed and Load order action bars (tooltip names the last change). Message "Undone: <label>". Covers mod toggles, moves, group changes, plugin toggles, sort and mod removal.

- Demo handlers: `A.undo`
- Stories: US-MODS-23, US-PAGES-04, US-SHELL-07
- Screenshots: `screens/shell/13-toast-undo.png`

### F-OVERLAY-03 Dialog frame

520 px wide (760 wide variant), radius 20, padding 20/22, scrim closes the dialog (except while an install runs). Enter runs the last primary or danger button, Escape cancels, Tab wraps. Focus starts on the first of: field, selected item, picker item, option, OK, primary. Focus returns to the opener.

- Demo handlers: `A.dlgClose`, `A.scrim`
- Stories: US-SHELL-05
- Screenshots: `screens/shell/10-quit-confirm.png`, `screens/shell/12-name-dialog.png`

### F-OVERLAY-04 Confirm dialogs

Delete profile (with what goes and what stays, F-PROF-02), delete version (F-VERS-07), delete group, remove mod from all profiles, stop LOD build, use or remove engine build, go back to an engine, revert to a version, clean cache, start setup again, quit, go back to a slider, list or switch in Game settings (F-GAME-06), remove a collection, remove a Nexus key. Cancel (ghost) then the primary; danger styling for destructive ones.

- Demo handlers: `A.doDeleteProfile`, `A.doVDelete`, `A.doDeleteGroup`, `A.doRemoveMod`, `A.doFarCancel`, `A.doUseBuild`, `A.doRemoveBuild`, `A.doRevert`, `A.doClean`, `A.doReset`, `A.gsHandOff`, `A.mlRemoveOk`
- Stories: US-SHELL-05, US-MODS-19, US-PAGES-11, US-PAGES-25
- Screenshots: `../design/screenshots/NN-mods-remove-confirm.png`, `screens/shell/10-quit-confirm.png`, `screens/shell/12-name-dialog.png`

### F-OVERLAY-05 Name dialog

Create, rename, duplicate profile or group, and create a version (F-VERS-06). Max 40 characters, OK disabled when empty, duplicates (case-insensitive) blocked with an inline error "A profile with that name exists.", Enter submits.

- Demo handlers: `A.nameOk`, `IN.dlgName`, `A.vCreateOk`
- Stories: US-TESTS-14, US-TESTS-15, US-TESTS-16, US-MODS-07, US-MODS-08
- Screenshots: `../design/screenshots/NN-mods-new-group.png`

### F-OVERLAY-06 Folder picker

One dialog for the game folder, the Fallout 3 folder, the storage folder and the TTW installer file. Title varies ("Pick the game folder", "Pick the Fallout 3 folder", "Pick a storage folder", "Pick the TTW installer file"), free space per folder, "Use this folder" disabled until a row is selected, arrow keys move the selection. A file that is not the TTW installer is refused with a toast.

- Demo handlers: `A.pickFolder`, `A.folderSel`, `A.folderOk`
- Stories: US-SHELL-15, US-START-02, US-START-03
- Screenshots: `../design/screenshots/NN-wizard-2-game-notfound.png`, `../design/screenshots/NN-wizard-3-storage.png`

### F-OVERLAY-07 Menus

Anchored under their button with a 6 px gap, flip above when there is no room, clamped 8 px inside the window; min 220 px, items 38 px, radius 14, "pop" 0.12 s. First enabled item focused; Arrow Up/Down wrap, Home/End, Tab closes, Escape closes and returns focus to the anchor. Menu ids: profile, group, benchmark point, location picture set.

- Demo handlers: `A.profMenu`, `A.grpMenu`, `A.ptMenu`, `A.picMenu`
- Stories: US-SHELL-06, US-MODS-13
- Screenshots: `../design/screenshots/NN-profile-menu.png`, `../design/screenshots/NN-mods-group-menu.png`, `screens/shell/11-profile-menu.png`

### F-OVERLAY-08 Command palette

Ctrl K toggles. 600 px wide, up to 9 rows of 42 px. Items: the thirteen pages (Home, Installed, Collections, Versions, Load order, LOD, Side by side, Benchmarks, Stability tests, Game settings, System, Doctor, Settings), Play, Install mod…, Sort the load order, Build the LOD, Run a stability test, Run the benchmark, Check for updates, New profile…, Add a collection from Nexus…, Import a collection…, Export this profile as a collection…, Nexus key, Make a bug report…, Switch to <profile>, every mod. Kind tags Page, Action, Profile, Mod. Arrow keys and Enter; "Nothing found."; a mod opens its details with filters cleared.

- Demo handlers: `A.palette`, `A.palGo`, `A.findMod`, `IN.palQ`
- Stories: US-SHELL-02, US-MODS-30
- Screenshots: `../design/screenshots/NN-palette.png`, `screens/shell/08-palette-mod.png`

### F-OVERLAY-09 Shortcuts sheet

Opened by "?" (not while typing, not with a dialog open) or the Shortcuts button. Rows: Ctrl K, ?, Alt ↑/↓, Space, Enter, Esc. Focus on Close.

- Demo handlers: `A.shortcuts`
- Stories: US-SHELL-03
- Screenshots: `../design/screenshots/NN-shortcuts.png`, `screens/shell/09-shortcuts-sheet.png`

### F-OVERLAY-10 Quit confirm

Close opens "Quit Raul's Toolbox?" with "Running jobs stop. Your profiles are saved." The demo's Quit only closes the dialog; the app must quit and stop jobs.

- Demo handlers: `A.quitAsk`
- Stories: US-SHELL-04
- Screenshots: `screens/shell/10-quit-confirm.png`

### F-OVERLAY-11 Busy states

Spinners spin (1 s), progress bars with sheen or indeterminate slide, "Looking…" text, busy buttons spin their icon. Reduce motion swaps the spin for a slow pulse.

- Demo handlers: none (rendering only)
- Stories: US-SHELL-10
- Screenshots: `../design/screenshots/NN-far-building-reduced-motion.png`, `screens/shell/18-settings-reduce-motion-on.png`

### F-OVERLAY-12 Open links

Opening external pages (TTW download, original mod, our repository, file browser, the Nexus key page, a collection page). In the demo only a toast.

- Demo handlers: `A.openLink`, `A.nxLink`
- Stories: US-PAGES-18, US-MODS-03
- Screenshots: none


## Focus, keyboard, accessibility

### F-ACCESS-01 Focus look

Text fields: caret only, no outline. Other controls: one 1 px outline in accent at 75 % on keyboard focus only (none on mouse focus). Rows, section headers, log lines and palette items get the selection tint instead.

- Demo handlers: none (rendering only)
- Stories: US-SHELL-01, US-SHELL-05
- Screenshots: `screens/shell/01-walk-home.png`, `screens/shell/10-quit-confirm.png`, `screens/shell/12-name-dialog.png`

### F-ACCESS-02 Whole-row click targets

Clicking a row folds it or flips its switch; nested buttons, grips, inputs, selects and labels keep their own action. Hit area 44x44 around small controls.

- Demo handlers: `A.rowOpen`, `A.gfxTog`
- Stories: US-SHELL-08
- Screenshots: none

### F-ACCESS-03 Keyboard map

Tab order top bar then sidebar then content. Alt+↑/↓ moves the focused mod, group or plugin. Space switches or ticks. Enter opens the focused row. Escape order: menu, palette, dialog, test panel, drag.

- Demo handlers: `A.modMove`, `A.grpMove`
- Stories: US-SHELL-01, US-SHELL-15, US-MODS-16, US-PAGES-07
- Screenshots: `screens/shell/01-walk-home.png`

### F-ACCESS-04 High contrast

Black background, white text, 1 px outlines on blocks and controls, brighter status colours. Setting under Appearance.

- Demo handlers: `A.gset`
- Stories: US-SHELL-11
- Screenshots: `../design/screenshots/NN-settings-high-contrast.png`, `screens/shell/19-settings-high-contrast.png`

### F-ACCESS-05 Larger text

Base font 14 px becomes 15.5 px; no horizontal overflow.

- Demo handlers: `A.gset`
- Stories: US-SHELL-11
- Screenshots: `screens/shell/19-settings-high-contrast.png`

### F-ACCESS-06 Reduce motion

In-app switch and the OS setting: animations and transitions go to 0.01 ms, spinners become a 1.6 s pulse, indeterminate bar parked at 35 %.

- Demo handlers: `A.gset`
- Stories: US-SHELL-10, US-PAGES-31
- Screenshots: `../design/screenshots/NN-far-building-reduced-motion.png`, `screens/shell/18-settings-reduce-motion-on.png`


## First start: setup wizard

### F-SETUP-01 Wizard frame

Step bar with done and current states. The steps are Welcome, Game, Storage, Engine, TTW, Profile, Mods (only when the profile is a collection, F-SETUP-11), LOD and Done. Own action bar with Back (hidden on step 1) and Next. The step is stored and resumes after a reload; a reload during the engine install drops the job (DEMO-BUGS start 5).

- Demo handlers: `A.wizNext`, `A.wizBack`
- Stories: US-START-09, US-START-01
- Screenshots: `../design/screenshots/NN-wizard-1-welcome.png`

### F-SETUP-02 Welcome

Copy "About 5 minutes, plus the LOD build".

- Demo handlers: `A.wizNext`
- Stories: US-START-01
- Screenshots: `../design/screenshots/NN-wizard-1-welcome.png`

### F-SETUP-03 Game step

Find automatically ("Looking…"), found ("Version 1.4.0.525 · all DLC found"), not found, wrong folder ("That folder has no FalloutNV.exe"), Browse to the picker. Next disabled until found.

- Demo handlers: `A.findFolder`, `A.pickFolder`, `A.folderSel`, `A.folderOk`
- Stories: US-START-02
- Screenshots: `../design/screenshots/NN-wizard-2-game-finding.png`, `../design/screenshots/NN-wizard-2-game-found.png`, `../design/screenshots/NN-wizard-2-game-notfound.png`, `../design/screenshots/NN-wizard-2-game-wrongfolder.png`

### F-SETUP-04 Storage step

Defaults to a drive on entry; free space and needed-space bar ("About 30 GB for mods, LOD and TTW"); low-space banner with "Pick another drive"; note "Mods live here, never in the game folder."

- Demo handlers: `A.pickFolder`, `A.folderOk`
- Stories: US-START-03
- Screenshots: `../design/screenshots/NN-wizard-3-storage.png`, `../design/screenshots/NN-wizard-3-storage-low.png`

### F-SETUP-05 Engine step

Install with staged progress (Downloading, Checking the download, Unpacking); failure with "Try again".

- Demo handlers: `A.wizEngine`
- Stories: US-START-04
- Screenshots: `../design/screenshots/NN-wizard-4-engine.png`, `../design/screenshots/NN-wizard-4-engine-installing.png`

### F-SETUP-06 TTW step

Optional. Find Fallout 3 on entry, a "TTW installer file" row (F-TTW-03) with Browse… and Find, "Install TTW", "Skip for now", "Install TTW instead" to undo a skip, four install stages, added banner.

- Demo handlers: `A.wizTtw`, `A.ttwFind`
- Stories: US-START-05
- Screenshots: `../design/screenshots/NN-wizard-5-ttw.png`, `../design/screenshots/NN-wizard-5-ttw-installing.png`, `../design/screenshots/NN-wizard-5-ttw-added.png`

### F-SETUP-07 Profile step

Cards: the three examples Vanilla+, Beautiful and Hardcore, then Empty (every mod disabled) and Import a collection ("From a file"). Beautiful is the one card for the Beautiful collection (332 mods, installed in order from your downloads, tag "requires TTW"); the separate "Beautiful list" card is gone. The example cards show "N mods enabled", "· uses TTW" and a "Tested stable" tag. The choice sets the profile's default LOD quality. Every card with mods except Empty makes the Mods step (F-SETUP-11) appear. Import a collection takes its file on that step (F-IMPORT-01).

- Demo handlers: `A.wizProf`, `A.wizFinish`
- Stories: US-START-06, US-LISTS-12
- Screenshots: `../design/screenshots/NN-wizard-6-profile.png`, `../design/screenshots/NN-wizard-6-profile-with-lists.png`

### F-SETUP-08 LOD step

Quality presets with "About N min · M GB", preview, Build now, Later, "Build now instead", five build stages with percent.

- Demo handlers: `A.wizQ`, `A.wizFar`
- Stories: US-START-07
- Screenshots: `../design/screenshots/NN-wizard-7-farview.png`, `../design/screenshots/NN-wizard-7-farview-building.png`

### F-SETUP-09 Done step

Summary rows (game, storage free, engine, TTW, profile, collection when there is one, LOD) and Finish into Home. Skipped parts show later on Home.

- Demo handlers: `A.wizFinish`
- Stories: US-START-08, US-START-12
- Screenshots: `../design/screenshots/NN-wizard-8-done.png`, `../design/screenshots/NN-home-skipped-ttw-later-far.png`

### F-SETUP-10 Start setup again

System or Settings > Advanced, confirm "forgets every choice, profile change and test result… Your game folder is not touched."

- Demo handlers: `A.resetAll`, `A.doReset`
- Stories: US-START-17
- Screenshots: `../design/screenshots/NN-reset-to-wizard.png`

### F-SETUP-11 Mods step for a profile with mods

Shown after the Profile step for Vanilla+, Beautiful, Hardcore and an imported collection; not for Empty or an MO2 import, whose mods are already local. Vanilla+ and Hardcore install their own mods (the same plan and install as a collection, with the profile's own mod ids); Beautiful installs the Beautiful collection into the Beautiful profile; an imported collection shows "Import a collection…" until its file is in. The mods of a starting profile are taken out while setup runs and come back if another start is picked. Heading "Mods" with the text "Raul gets the mods of <collection> and installs them in order. With a Premium Nexus key it downloads for you.", the Nexus key field, the collection's tiles and list (as on the collection page, F-LISTS-02), and the action bar: Back, "Skip for now" (skips the rest of this step and goes on to LOD; the collection keeps what is left on its page), "Open next N pages" and Cancel while a run is going, and Next. Next waits until nothing is left to do ("Next: N mods missing" while mods are missing).

- Demo handlers: `A.wizModsLater`, `A.mlOpenTen`, `A.mlCancel`, `A.wizNext`
- Stories: US-LISTS-12, US-LISTS-06
- Screenshots: `../design/screenshots/NN-wizard-6-mods-step.png`


## Home

### F-HOME-01 Layout

Single column; no recent sessions, no run settings, no toolbox or storage rows unless they need attention.

- Demo handlers: `A.nav`
- Stories: US-START-11
- Screenshots: `../design/screenshots/NN-home-after-setup.png`, `../design/screenshots/NN-home-beautiful.png`

### F-HOME-02 Stability banner

Shown when the exact mod set and order is untested. Buttons: Not now (hides until the setup changes again, toast "Hidden until the mod setup changes"), Revert to last stable (only if one exists), Run stability test. While a test runs it shows "Stability test running · N %" and Show test. Same card on Installed, Load order and Versions.

- Demo handlers: `A.recDismiss`, `A.vRevertStable`, `A.stabGo`, `A.stabShow`
- Stories: US-START-10, US-TESTS-13, US-MODS-22
- Screenshots: `../design/screenshots/NN-mods-untested-card.png`

### F-HOME-03 Status card

State phrase (Ready to play, Ready, with warnings, Needs attention, Checking your setup, Starting the game, Playing, Play stopped), live profile, "Tested stable" or "Not tested yet" tag, Last played ("<day> · <duration>") and one playtime total.

- Demo handlers: `A.nav`
- Stories: US-START-11, US-START-15
- Screenshots: `../design/screenshots/NN-home-beautiful.png`, `../design/screenshots/NN-home-after-play.png`

### F-HOME-04 Setup list

Whole rows, each goes to the place that fixes it: Fallout: New Vegas OK, Tale of Two Wastelands (Installed / Installed, disabled here / Not installed), Mods, Load order (OK or "N out of order"), LOD (Up to date / Not built / Out of date). Storage, engine (Damaged, Repair engine) and mod-setup rows appear only when they need attention. Missing master shown here.

- Demo handlers: `A.nav`, `A.repairEngine`, `A.cleanCache`
- Stories: US-START-11, US-START-12, US-MODS-20
- Screenshots: `../design/screenshots/NN-home-after-setup.png`, `../design/screenshots/NN-home-missing-master.png`, `../design/screenshots/NN-home-skipped-ttw-later-far.png`


## Play

### F-PLAY-01 Play check

Play rechecks the setup: per-row Checking or Waiting, progress bar, Cancel; top bar "Checking N/M".

- Demo handlers: `A.play`, `A.playCancel`
- Stories: US-START-13
- Screenshots: `../design/screenshots/NN-play-checking.png`

### F-PLAY-02 Warnings card

"Before you play: N warnings", per-warning fix buttons, Revert to last stable on the untested warning, Cancel, Play anyway.

- Demo handlers: `A.playAnyway`, `A.vRevertStable`
- Stories: US-START-13
- Screenshots: `../design/screenshots/NN-play-result-beautiful.png`

### F-PLAY-03 Failed card

"Play stopped: N checks failed", each failed check with its reason, "Check again" and the first failure's fix. No Play anyway.

- Demo handlers: `A.play`
- Stories: US-START-14
- Screenshots: `../design/screenshots/NN-play-failed.png`

### F-PLAY-04 Starting and running

Starting (1.5 s, "Loading your mods"), then running with Stop (no confirm). Stop records a session, toast "Played N. Added to your playtime"; Last played and the playtime total update.

- Demo handlers: `A.stopGame`
- Stories: US-START-15
- Screenshots: `../design/screenshots/NN-play-running.png`, `../design/screenshots/NN-home-after-play.png`


## Installed page

Sidebar MODS > Installed. The page has no tabs: benchmarks, stability tests and pictures are pages of their own (TEST), collections are on Collections (LISTS), and versions are on Versions (VERS).

### F-MODS-01 Page frame

Header status "N of M enabled" (for example "329 of 344 enabled"), then the untested-change card (F-HOME-02) when the setup is untested, then the search, filters and the list. Action bar: Undo, New group, Install mod….

- Demo handlers: `A.nav`, `A.install`
- Stories: US-MODS-22
- Screenshots: `../design/screenshots/NN-mods-list.png`

### F-MODS-02 Search and filters

Search matches mod names and plugin file names, highlights hits. Filters All N / Enabled N / Disabled N / Attention N. "No mods match" empty text with Clear filters.

- Demo handlers: `IN.q`, `A.filt`, `A.clearFilt`
- Stories: US-MODS-01, US-MODS-02
- Screenshots: `../design/screenshots/NN-mods-search.png`

### F-MODS-03 Built into the engine group

Foldable group "Built into the engine" with its count and the tag "Always enabled", and an info tooltip. Rows show "Built in" or "In progress", a lock icon, and two icon links "Original mod: X" and "Our version of X". Never a percentage; rows do not fold out.

- Demo handlers: `A.sec`, `A.openLink`
- Stories: US-MODS-03
- Screenshots: `../design/screenshots/NN-mods-builtin.png`

### F-MODS-04 Locked plugin lists

The always-on plugin lists (Base game, and TTW's plugins) live on Load order, not on Installed. A mod's own bundled plugins show in its details.

- Demo handlers: `A.rowOpen`
- Stories: US-MODS-04
- Screenshots: none

### F-MODS-05 Tale of Two Wastelands group

A group "Tale of Two Wastelands" with its count. Its first row is the TTW bundle (tag "Bundle", version, size, switch to enable or disable TTW for this profile, "Update available" tag when there is one). Below it, the parts: Operation Anchorage, The Pitt, Broken Steel, Point Lookout and Mothership Zeta (tag "Fallout 3 DLC", the plugin name, a switch per part), then "Fallout 3" and "TTW core files" (tag "Always enabled with TTW"). "Update TTW…" and "Check for TTW update" (toast "TTW 3.4.1 is ready" or "TTW 3.4 is the newest"). When TTW is not installed: a row that starts the TTW flow.

- Demo handlers: `A.ttwToggle`, `A.ttwPart`, `A.ttwCheck`, `A.ttwStart`
- Stories: US-MODS-05, US-MODS-06
- Screenshots: `../design/screenshots/NN-mods-ttw-not-added.png`

### F-MODS-06 Groups

Create (before Ungrouped), rename, delete with confirm (mods move to Ungrouped), fold, member count, tri-state switch (on, off, mixed) to toggle all, move up or down from the menu or Alt+↑/↓, drag the card to reorder. Ungrouped cannot be renamed or deleted. Empty group text "Empty group. Drag mods here, or use Move to group in a mod's details."

- Demo handlers: `A.newGroup`, `A.grpRename`, `A.doDeleteGroup`, `A.grpFold`, `A.grpToggle`, `A.grpMove`, `A.grpMenu`
- Stories: US-MODS-07, US-MODS-08, US-MODS-09, US-MODS-10, US-MODS-11, US-MODS-12, US-MODS-13
- Screenshots: `../design/screenshots/NN-mods-group-menu.png`, `../design/screenshots/NN-mods-new-group.png`, `../design/screenshots/NN-mods-drag.png`, `../design/screenshots/NN-mods-after-drag.png`

### F-MODS-07 Mod row

Grip, continuous row number, checkbox (the only enable or disable control in the row), name, kind tag (Engine plugin, Files only), version, attention tag, chevron. Click the row to fold details open downwards.

- Demo handlers: `A.modToggle`, `A.rowOpen`
- Stories: US-MODS-14, US-MODS-15
- Screenshots: `../design/screenshots/NN-mods-row-open.png`

### F-MODS-08 Mod details

What it does, Plugins, chosen install Options, Size, Installed date, Group dropdown, Up and Down buttons, Remove.

- Demo handlers: `A.rowOpen`, `IN.modGroup`, `A.modMove`
- Stories: US-MODS-15, US-MODS-16, US-MODS-18
- Screenshots: `../design/screenshots/NN-mods-row-open.png`

### F-MODS-09 Drag and drop

Grips start a pointer drag: ghost "Moving", drop line, auto-scroll near the edge, Escape cancels. Mods drop into other groups; groups reorder.

- Demo handlers: `A.modMove`
- Stories: US-MODS-17, US-MODS-12
- Screenshots: `../design/screenshots/NN-mods-drag.png`, `../design/screenshots/NN-mods-after-drag.png`

### F-MODS-10 Remove mod

"Delete X?" says the mod is deleted from this device (files and plugins go; the archive stays in your downloads and Undo brings it back), then "The mod will be removed from the following profiles:" with every profile and its count of versions that use the mod (or "No version uses it"). Mods are shared, so deleting is global. Buttons: Cancel, "Delete mod".

- Demo handlers: `A.modRemove`, `A.doRemoveMod`
- Stories: US-MODS-19
- Screenshots: `../design/screenshots/NN-mods-remove-confirm.png`, `../design/screenshots/NN-mod-delete-profiles.png`

### F-MODS-11 Missing master

Row tag "Needs X", Installed and Load order badges, Home row, Load order rows, Doctor. One shared check.

- Demo handlers: `A.nav`
- Stories: US-MODS-20, US-MODS-21
- Screenshots: `../design/screenshots/NN-load-missing-master.png`, `../design/screenshots/NN-home-missing-master.png`

### F-MODS-12 Empty and shared library

Empty profile: info banner "No mods in X yet" with Install mod…. A new profile copies the shared library with every mod disabled.

- Demo handlers: `A.profNew`
- Stories: US-MODS-24, US-MODS-25
- Screenshots: `../design/screenshots/NN-mods-hardcore-shared-library.png`, `../design/screenshots/NN-mods-empty-profile.png`


## Install a mod (dialog)

### F-INSTALL-01 Pick an archive

List with sizes and "has install options"; already installed archives disabled with an "Installed" tag; Browse; cancel the picker.

- Demo handlers: `A.install`, `A.archSel`
- Stories: US-MODS-27
- Screenshots: `../design/screenshots/NN-install-pick.png`

### F-INSTALL-02 Install options

Pages of radio or check groups. The picture is the main part of the dialog: it spans the dialog's width above the choices, follows the choice, and a click opens it full size (Escape or a click closes only the picture). Defaults chosen; patch options recommended with a "You have this mod" tag. The same dialog asks a collection's questions, mod after mod.

- Demo handlers: `A.optPick`, `A.instNext`, `A.instBack`, `A.picZoom`, `A.zoomClose`
- Stories: US-MODS-26
- Screenshots: `../design/screenshots/NN-install-options-1.png`, `../design/screenshots/NN-install-options-2.png`, `../design/screenshots/NN-install-options-picture.png`, `../design/screenshots/NN-install-options-picture-full.png`

### F-INSTALL-03 Review

Version, Plugins, Options, Group dropdown, missing-master warning, note "Plugins go to the end of the load order. Sort puts them in place."

- Demo handlers: `IN.instGroup`, `A.instGo`
- Stories: US-MODS-26
- Screenshots: `../design/screenshots/NN-install-review.png`

### F-INSTALL-04 Install progress

Three stages with progress; Cancel returns to Review; Escape and scrim ignored while busy; done state.

- Demo handlers: `A.instGo`, `A.instCancel`
- Stories: US-MODS-29, US-MODS-27
- Screenshots: `../design/screenshots/NN-install-busy.png`, `../design/screenshots/NN-install-done.png`

### F-INSTALL-05 Broken archive

Error state with Pick another and Close.

- Demo handlers: `A.archSel`
- Stories: US-MODS-28
- Screenshots: `../design/screenshots/NN-install-broken.png`


## Benchmarks, Stability tests and Side by side (TEST)

Three pages of the PLAY and MODS groups. Stability tests and Benchmarks are on PLAY; Side by side is on MODS.

### F-TEST-01 Stability test

Page Stability tests. Run (about 20 min, 40 places, "Loads 40 places, travels, about 20 min"); live stage text ("Loading cells · N of 40", "Travelling across the map", "Saving and reloading") and "N % · about N min left · crashes 0 · hitches N" under it, the progress bar with Cancel at its right end; while it runs the card shows nothing else (the known stable versions and the plan note come back with the result). Passed: result line "Passed: N cells, N min, N hitches", sets "Tested stable", adds the setup to Known stable. Crashed: "Crashed: in <place> after N min", Show in log.

- Demo handlers: `A.stabGo`, `A.cancelJob`, `A.logFilter`
- Stories: US-TESTS-01, US-TESTS-02, US-TESTS-03
- Screenshots: `../design/screenshots/NN-test-stability-running.png`, `../design/screenshots/NN-test-stability-passed.png`, `../design/screenshots/NN-test-stability-crashed.png`

### F-TEST-02 Known stable setups

On Stability tests, a foldable list with count; per entry "N mods (+ TTW)", "Passed <date>", "Matches now" tag, Forget. Empty text "None yet. A passed test adds the setup here." Forgetting the current one brings the banner back.

- Demo handlers: `A.forgetStable`
- Stories: US-TESTS-04, US-TESTS-05
- Screenshots: `../design/screenshots/NN-test-stability-passed.png`

### F-TEST-03 Benchmark

Page Benchmarks. "Run benchmark" in the section header; live route stages and fps; Cancel. Result tiles (Average, 1 % low, Frame time with p99, % against the previous run, "First run"); history chart of up to 8 runs (average line, dashed 1 % low, change markers, "Changes to the setup", "Includes example runs"); clickable points open the benchmark point menu (fps, version, "Revert to this version…"). Empty "No benchmark for <profile> yet."

- Demo handlers: `A.benchGo`, `A.ptMenu`
- Stories: US-TESTS-06
- Screenshots: `../design/screenshots/NN-test-bench-running.png`, `../design/screenshots/NN-test-bench-done.png`

### F-TEST-04 Location pictures

Page Side by side. Take pictures (Cancel while taking) makes one picture set per version. 44 places in 5 areas; world tabs New Vegas and, with TTW, Capital Wasteland; one scrolling row of places with "All N" to expand; search across worlds; empty states "No place matches", "No pictures yet.".

- Demo handlers: `A.picsGo`, `A.picWorld`, `A.picAll`, `A.picPlace`, `A.picMode`, `IN.picQ`
- Stories: US-TESTS-07, US-TESTS-08
- Screenshots: `../design/screenshots/NN-test-pictures-zoom.png`

### F-TEST-05 Zoom and pan

Wheel zoom around the cursor, drag to pan, double-click resets, chips Single, 1x, 2x, 4x and 8x; the pictures of both sides share zoom and pan.

- Demo handlers: `A.zoom`
- Stories: US-TESTS-09
- Screenshots: `../design/screenshots/NN-test-pictures-zoom.png`

### F-TEST-06 Log

On Stability tests: header chips with warning and error counts or "Clean" (static counts, not links; the jump into the filtered log is the "Show in log" button on a crashed stability result); preview of the last 3 non-info lines; Full log fold "Full log · N lines"; filter All, Warnings, Errors; search; expand lines; "Nothing matches."

- Demo handlers: `A.logF`, `A.logOpen`, `A.logFilter`, `IN.logQ`
- Stories: US-TESTS-10
- Screenshots: `../design/screenshots/NN-test-log.png`

### F-TEST-07 Side by side compares two versions

Page Side by side with two sides, A and B. Each side has its own picker for the profile and the version (for example "Beautiful · Wasteland Flora Overhaul enabled · current" against "Beautiful · First version"), so one side can show another profile. Pictures of the chosen versions are shown.

- Demo handlers: `A.picSet`, `A.picMode`, `IN.picA`, `IN.picB`
- Stories: US-TESTS-07
- Screenshots: `../design/screenshots/NN-test-pictures-compare.png`


## Versions

Page Versions, under MODS. A version is a saved point of a profile: its enabled mods and their order, plugins, TTW choice and parts, LOD settings and groups. Game settings are not part of a version (they are global, F-GAME-01).

### F-VERS-01 Version history

Heading "Versions of <profile>" with "N versions · size" and the version list, newest first, with a "Current" tag, fps tag, status chip (Stable, Not tested, Crashed) and the version's size ("0.3 GB"). Each row shows its date and what it started from ("Started with 9 mods enabled" for the first version). Expand for the mods, plugins, stability and benchmark. The page has the standard stability banner (F-HOME-02) when the setup is untested.

- Demo handlers: `A.vexp`, `A.vopen`
- Stories: US-VERS-06
- Screenshots: `../design/screenshots/NN-versions.png`

### F-VERS-02 Revert

"Revert…" for earlier, "Use this version…" for later versions, with confirm; newer versions are kept; clears the undo stack.

- Demo handlers: `A.vRevert`, `A.doRevert`
- Stories: US-VERS-07, US-VERS-08
- Screenshots: none

### F-VERS-03 Revert to last stable

One function, four entry points: Home banner, Play warnings card, Installed and Load order banners, Versions.

- Demo handlers: `A.vRevertStable`
- Stories: US-VERS-09, US-TESTS-13
- Screenshots: `../design/screenshots/NN-play-result-beautiful.png`

### F-VERS-04 Changes bar

When the profile has changes that are not in a version, a floating bar appears on Home, Installed, Collections, Versions, Benchmarks, Stability tests, Side by side, Load order, LOD and Settings: "You have unsaved changes" with the button "View changes". Nothing is a version until the player saves one (F-VERS-05, F-VERS-06). The bar sits bottom right, left of the action bar when there is one. Reverting or going to another version asks first; the confirm says that unsaved changes are dropped.

- Demo handlers: `A.vChanges`, `versionBar()`
- Stories: US-TESTS-13
- Screenshots: `../design/screenshots/NN-version-bar.png`

### F-VERS-05 View changes dialog

"Changes to <profile>" with collapsible sections, one per kind of change (Mods installed, Mods removed, Enabled or disabled, Load order, Groups, Plugins, LOD settings, Tale of Two Wastelands), each with its count. Each line shows the name, before → after (for example "disabled → enabled", "#4 → #2", "renamed Old → New") and an undo icon that reverts that line. The footer has "Discard all", "Create new version…" and "Save to <current version name>" (primary). With no changes left it says "No changes left." and Close.

- Demo handlers: `A.vChanges`, `A.vDiscard`, `A.vSaveCur`, `A.vcFold`, `A.vlineUndo`
- Stories: US-TESTS-13
- Screenshots: `../design/screenshots/NN-version-changes-dialog.png`

### F-VERS-06 Create new version dialog

From View changes, "Create new version…" asks for a name ("Create new version", "The current mods and order are kept under this name" in the demo text, with the current version left as it was). Back returns to the changes; Create (disabled while the name is empty) makes the version and clears the changes bar. A name in use is refused inline. Name max 40 characters.

- Demo handlers: `A.vCreateStart`, `A.vCreateBack`, `A.vCreateOk`, `IN.vcName`
- Stories: US-TESTS-13
- Screenshots: `../design/screenshots/NN-version-save-dialog.png`

### F-VERS-07 Delete a version

"Delete version…" on a version that is not current. The dialog "Delete “<name>”?" says what it frees ("Frees 0.3 GB") and lists what goes and what stays in rows, as for a profile (F-PROF-02). Buttons Cancel and Delete. The current version cannot be deleted.

- Demo handlers: `A.vDelete`, `A.doVDelete`
- Stories: US-VERS-10, US-VERS-11
- Screenshots: `../design/screenshots/NN-version-delete.png`


## Profiles

### F-PROF-01 Profile menu

Lists profiles with a "not tested" note and a check on the current; New, Duplicate, Rename, Delete. Switching and Delete are disabled while a job runs; Delete disabled with one profile. Reachable from the top bar only.

- Demo handlers: `A.profMenu`
- Stories: US-PAGES-08
- Screenshots: `../design/screenshots/NN-profile-menu.png`

### F-PROF-02 Create, duplicate, rename, delete

New copies the shared library with the mods disabled; Duplicate copies mods, groups, order, settings, LOD and known stable but not test history ("Copied from X"); delete confirms and switches to the first profile. The delete dialog "Delete “<profile>”?" says "Frees N GB" and lists what goes (Versions, Picture sets, Benchmarks and stability tests, each with its count and size and "Deleted") and that installed mods stay and other profiles can use them.

- Demo handlers: `A.profNew`, `A.profDup`, `A.profRename`, `A.profDelete`, `A.doDeleteProfile`
- Stories: US-TESTS-14, US-TESTS-15, US-TESTS-16, US-VERS-12, US-VERS-13
- Screenshots: `../design/screenshots/NN-profile-duplicate.png`, `../design/screenshots/NN-profile-delete.png`

### F-PROF-03 Switch

Toast says what changes; resets sort preview, open rows, picture selections; builds and tests are keyed per profile.

- Demo handlers: `A.profSwitch`
- Stories: US-PAGES-08
- Screenshots: `../design/screenshots/NN-profile-menu.png`

### F-PROF-04 Shared and per profile

Shared: installed mods, group names and members, Game settings (one set for every profile, F-GAME-01). Per profile: enabled set, order, LOD, test history, versions, pictures and benchmarks.

- Demo handlers: `A.profSwitch`
- Stories: US-TESTS-19
- Screenshots: `../design/screenshots/NN-mods-hardcore-shared-library.png`


## Load order

### F-LOAD-01 Plugin list

Header "N plugins · M enabled · sorted/preview/missing masters/out of order". Locked sections Base game (10, "always enabled") and the TTW plugins when TTW is on, foldable, with lock icons. Your plugins with grip, number, checkbox, owning mod, a note from the LOOT sorting rules where one applies, tags "Out of order", "Up N", "Down N". "No plugins yet. Mods with plugins add them here." when empty.

- Demo handlers: `A.plugToggle`
- Stories: US-PAGES-01, US-PAGES-04
- Screenshots: `../design/screenshots/NN-load-hardcore.png`

### F-LOAD-02 Search and filters

Search matches plugin and owning mod names; All and Out of order filters (All and Moved in preview).

- Demo handlers: `IN.lq`, `A.lfilt`
- Stories: US-PAGES-02, US-PAGES-03
- Screenshots: `../design/screenshots/NN-load-hardcore.png`

### F-LOAD-03 Missing masters

Red line "Needs X, which is disabled or missing" and red badge.

- Demo handlers: `A.nav`
- Stories: US-PAGES-01
- Screenshots: `../design/screenshots/NN-load-missing-master.png`

### F-LOAD-04 Move plugins

Drag with grip or Alt+↑/↓; drag disabled in preview.

- Demo handlers: `A.modMove`
- Stories: US-PAGES-07
- Screenshots: none

### F-LOAD-05 Sort

Sort… shows a preview: list in the proposed order, moved rows marked, card "The N moves" or "Already sorted"; Apply (disabled "Nothing to move") or Cancel; note "A restore point is made first, and Undo stays after." A plugin can be locked with the lock button on its row: it shows a "Locked" tag and Sort leaves it where it is.

- Demo handlers: `A.sortGo`, `A.sortApply`, `A.sortCancel`, `A.plugLock`
- Stories: US-PAGES-05, US-PAGES-06
- Screenshots: `../design/screenshots/NN-load-sort-preview.png`, `../design/screenshots/NN-load-sorted.png`

### F-LOAD-06 Untested card

The untested-change card (F-HOME-02) appears above the list when the setup is untested; Not now hides it.

- Demo handlers: `A.recDismiss`
- Stories: US-PAGES-08
- Screenshots: none


## LOD

### F-LOD-01 States

Never built, building, done ("Built just now", size, quality tags), out of date after a quality or mod change ("Mods changed since the last build."). Button flips Build LOD and Rebuild LOD. The header carries "Manage in Installed" (the generated LOD group, F-EXTRA-08). Tooltip "Render distance"; never "Far view".

- Demo handlers: `A.farBuild`, `A.lodManage`
- Stories: US-PAGES-09, US-PAGES-12
- Screenshots: `../design/screenshots/NN-far-never.png`, `../design/screenshots/NN-far-done.png`, `../design/screenshots/NN-far-stale-quality.png`

### F-LOD-02 Build progress

Five named stages (Reading your mods, Terrain, Objects, Trees, Packing), "step N of 5", minutes left, sidebar badge, status line.

- Demo handlers: `A.farBuild`
- Stories: US-PAGES-10
- Screenshots: `../design/screenshots/NN-far-building.png`

### F-LOD-03 Stop a build

Confirm; the old LOD stays.

- Demo handlers: `A.farCancel`, `A.doFarCancel`
- Stories: US-PAGES-11
- Screenshots: none

### F-LOD-04 Quality presets

Presets with description and estimate "X GB · about N min"; picking one clears fine-tune values without a confirm (DEMO-BUGS pages 2).

- Demo handlers: `A.farQ`
- Stories: US-PAGES-13
- Screenshots: `../design/screenshots/NN-far-stale-quality.png`

### F-LOD-05 LOD settings page

Separate page: Distance slider 1-5 (Near to Very far), texture size 256/512/1024, tree density, Far desert plants switch; "Undo restore" (`raul lod settings undo`: it brings back what the last Restore defaults changed, and is off once anything changes after it), Restore defaults and Done; "Custom" tag on LOD. Restore defaults asks once (`Restore the default LOD settings?`, `These change:` with each changed setting, "Allow output in a git folder stays as it is"). Under Fine-tune a folded **Advanced settings** card, closed on every visit: a warning, a one-time "I understand that wrong values can leave distant land missing, slow or broken." and then the settings the app has (the worlds, what is built, which plugins and records to leave out, workers, memory; behind the lock: the git folder switch, object and land face trimming, water options, texture repeats, packing, and for terrain levels 4, 8, 16 and 32 the quality, vertex cap, texture sizes, shine and skirts). Each saves when it is left (`Setting saved.`), shows `Changed`, and the defaults are shown only where raul states them.

- Demo handlers: `A.fine`, `A.fineReset`, `A.doFineReset`, `A.fineUndo`, `A.advUnderstand`, `A.advSw`, `IN.advIn`, `IN.fineDist`, `A.nav`
- Stories: US-PAGES-14
- Screenshots: `../design/screenshots/NN-far-finetune.png`

### F-LOD-06 Details fold

Profile, built time, quality, size, worlds (Mojave and DLC, plus Capital Wasteland with TTW), mods included. Each profile keeps its own LOD.

- Demo handlers: `A.sec`
- Stories: US-PAGES-15
- Screenshots: `../design/screenshots/NN-far-details.png`

### F-LOD-07 A built LOD is reused

A LOD remembers the inputs it was built from (the mods, their order, the quality and the settings). Built once, it is reused: the example profiles start with built LODs and share one. A mod or quality change makes the LOD out of date (F-LOD-01); Rebuild LOD builds it again. Versions shows the size of each version.

- Demo handlers: `A.farBuild`, `A.lodManage`
- Stories: US-PAGES-12, US-PAGES-09
- Screenshots: `../design/screenshots/NN-far-done.png`


## Tale of Two Wastelands flow

### F-TTW-01 Entry points

Installed TTW group (the row "Install TTW…" when not installed), Home fix "Install TTW…", Settings row "Install…", mod details "Update TTW…" (jumps to the Install step). Installed stays lit in the sidebar.

- Demo handlers: `A.ttwStart`
- Stories: US-PAGES-16, US-MODS-06
- Screenshots: `../design/screenshots/NN-mods-ttw-not-added.png`

### F-TTW-02 Step 1 Fallout 3

Auto-find, Find, Browse via the folder picker; found, not found states; stepper with sub-status.

- Demo handlers: `A.findFolder`, `A.pickFolder`, `A.ttwNext`
- Stories: US-PAGES-16, US-PAGES-17
- Screenshots: `../design/screenshots/NN-ttw-1-notfound.png`, `../design/screenshots/NN-ttw-1-found.png`

### F-TTW-03 Step 2 TTW installer file

A row "TTW installer file" in the same layout as the Fallout 3 row: the file's path in Downloads (`Downloads › TTW_3.4.0.mpi`) or "No file yet", its status (Found, Looking…, Waiting for the file) and the buttons Browse… and Find. "Get the file" links to the TTW site. Find looks in Downloads; when it does not find the file, Watch Downloads keeps watching until the file arrives ("Watching your Downloads folder" banner). Next waits for the file.

- Demo handlers: `A.openLink`, `A.ttwNext`, `A.ttwFind`, `A.pickFolder`
- Stories: US-PAGES-18, US-EXTRA-06
- Screenshots: `../design/screenshots/NN-ttw-2.png`, `../design/screenshots/NN-ttw-2-watching.png`

### F-TTW-04 Step 3 Install

Space check (25 GB, free space, about 22 min); low space blocks Install with a banner offering "Free up space…" and "Change storage"; staged progress with minutes left; Cancel.

- Demo handlers: `A.ttwInstall`, `A.cleanCache`, `A.pickFolder`
- Stories: US-PAGES-19, US-PAGES-20
- Screenshots: `../design/screenshots/NN-ttw-3.png`, `../design/screenshots/NN-ttw-3-installing.png`

### F-TTW-05 Step 4 Done

"is in your mods; switch it on or off per profile in Installed"; the TTW group sits at the top; Close.

- Demo handlers: `A.ttwClose`, `A.ttwBack`
- Stories: US-PAGES-20
- Screenshots: `../design/screenshots/NN-ttw-4-done.png`


## System

### F-SYSTEM-01 Check for updates

Runs when System opens (setting can turn it off; throttled to once per 5 min), spinner, "Checked N ago", Check again. Palette command too.

- Demo handlers: `A.checkUpdates`
- Stories: US-PAGES-21
- Screenshots: `../design/screenshots/NN-system-checking.png`

### F-SYSTEM-02 Toolbox and engine rows

Section "Toolbox and engine" with two rows. The row "Raul's Toolbox" (tag "This app") stands for the Toolbox and its parts; its fold shows the Toolbox's versions with what each changed (feat and fix lines, tags "With the update" and "Installed"). The row "Engine" (tag "Runs the game") has its own `Update to <version>` button (F-SYSTEM-05b). A row shows "current → new" when an update exists. Go back to <version>… appears when the previous version is kept.

- Demo handlers: `A.vopen`, `A.update`, `A.engUpdate`
- Stories: US-PAGES-22
- Screenshots: `../design/screenshots/NN-system.png`, `../design/screenshots/NN-system-changes.png`, `../design/screenshots/NN-system-parts-versions.png`

### F-SYSTEM-03 Update

`Update to <version>` on the Raul's Toolbox row; progress with stages (Downloading, Checking the download, Installing the parts, Restarting); Cancel; failure banner "The server didn't answer. Your current version is untouched." with Try again; success banner "Updated to <version>" with "<version> is kept, so you can go back." There is no UI to go back from a Toolbox update other than Go back to <version>… (F-EXTRA-07).

- Demo handlers: `A.update`
- Stories: US-PAGES-23, US-PAGES-24
- Screenshots: `../design/screenshots/NN-system-update-failed.png`, `../design/screenshots/NN-system-updating.png`, `../design/screenshots/NN-system-updated.png`

### F-SYSTEM-04 Engine builds

Foldable list with count, "In use" tag, Use this build… and Remove… with confirms; note "Older builds stay so you can go back if a new one misbehaves."

- Demo handlers: `A.useBuild`, `A.removeBuild`, `A.doUseBuild`, `A.doRemoveBuild`
- Stories: US-PAGES-25
- Screenshots: `../design/screenshots/NN-system-engines.png`

### F-SYSTEM-05 LOOT sorting rules

Own section "LOOT sorting rules": "Updated N ago" (or "Updating…"), "N new messages", the text "LOOT's community rules for sorting plugins", "Used by Sort on Load order" and Update LOOT rules with progress.

- Demo handlers: `A.mlUpdate`
- Stories: US-PAGES-26
- Screenshots: none

### F-SYSTEM-05b Update the engine on its own

`Update to <version>` on the Engine row. Progress with stages (Downloading, Checking the download, Installing next to the current engine, Checking that it starts), the text that the game keeps running on the current engine until the next start; failure banner `The engine update stopped` with the current engine untouched and Try again; success toast and the new engine in Engine builds. `Go back to engine <version>…` asks first and puts the previous engine back. The Toolbox does not move with it.

- Demo handlers: `A.engUpdate`, `A.engBack`, `A.doEngBack`
- Stories: US-PAGES-34
- Screenshots: `../design/screenshots/NN-system-engine-updating.png`, `../design/screenshots/NN-system-engine-updated.png`

### F-SYSTEM-06 Update all

The header button "Update all" (primary) appears when an update is available. It starts the Toolbox update and the engine update that are available, unless one is already running, and shows the progress of the engine ("Updating the engine to <version> · N %", "The game keeps running on <version> until the next start."). Cancel stops the running update. Check again sits beside it when nothing is available.

- Demo handlers: `A.updateAll`, `A.cancelJob`, `A.checkUpdates`
- Stories: US-PAGES-23, US-PAGES-34
- Screenshots: `../design/screenshots/NN-system-update-all.png`


## Doctor

### F-DOCTOR-01 Run checks

Run all checks / again with Cancel; items reveal as Not checked, Checking…, result; "Ran N ago · profile".

- Demo handlers: `A.docRun`
- Stories: US-PAGES-27
- Screenshots: `../design/screenshots/NN-doctor-not-run.png`, `../design/screenshots/NN-doctor-running.png`, `../design/screenshots/NN-doctor-results.png`

### F-DOCTOR-02 Results

Four foldable groups: Game and storage (Game folder, Game files, Toolbox storage); Engine and Toolbox (Engine, Raul's Toolbox); Mods and plugins (Masters, Load order, Plugin count N of 255, Script extenders); This profile (LOD, This version, Tale of Two Wastelands). Each item has a fix button where one applies: Find the game…, Free up space…, Repair engine, Open System, Show load order, Sort…, Install TTW…, Build LOD, Run stability test. Warns above 230 plugins.

- Demo handlers: `A.docFold`, `A.nav`
- Stories: US-PAGES-27
- Screenshots: `../design/screenshots/NN-doctor-results.png`

### F-DOCTOR-03 Repair engine

Fix for a damaged engine.

- Demo handlers: `A.repairEngine`
- Stories: US-PAGES-28
- Screenshots: none


## Settings

Settings holds the things that are not per game session: game installations, storage, Nexus Mods, updates, appearance and advanced items. Game settings is its own page (GAME).

### F-SETTINGS-01 Game installations

Fallout: New Vegas (Required) and Fallout 3 (For TTW) rows with Browse…, Find and status; TTW row with Add, or with "Installed" and "Show in Installed".

- Demo handlers: `A.findFolder`, `A.pickFolder`
- Stories: US-PAGES-32
- Screenshots: `../design/screenshots/NN-settings.png`

### F-SETTINGS-02 Toolbox storage

Storage folder, free space, download cache with Clean up… (disabled under 0.1 GB, confirm, "already empty" toast).

- Demo handlers: `A.pickFolder`, `A.cleanCache`, `A.doClean`
- Stories: US-PAGES-30
- Screenshots: `../design/screenshots/NN-settings-storage-profile.png`

### F-SETTINGS-04 Updates setting

Check for updates when System opens.

- Demo handlers: `A.gset`
- Stories: US-PAGES-32
- Screenshots: none

### F-SETTINGS-05 Appearance

High contrast, Larger text, Reduce motion (section folded by default, DEMO-BUGS pages 7).

- Demo handlers: `A.gset`
- Stories: US-PAGES-31
- Screenshots: `../design/screenshots/NN-settings-high-contrast.png`

### F-SETTINGS-06 Section folds

Sections fold; Game installations open by default.

- Demo handlers: `A.secS`
- Stories: US-PAGES-32
- Screenshots: none


## Game settings (GAME)

Sidebar PLAY > Game settings. The page is global: one set of game settings for every profile. It has two tabs, Options and INI files. Changes are kept as a draft until Save changes, so they never create a version.

### F-GAME-01 Page and tabs

Header "17 options" (the number of controls). Tabs "Options" (the controls, grouped in cards) and "INI files" (the game's files as text). The tab stays until changed.

- Demo handlers: `A.gsTab`, `A.nav`
- Stories: US-GAME-01, US-GAME-10
- Screenshots: `../design/screenshots/NN-game-options.png`

### F-GAME-02 Options cards

Five cards: Display (Display, Resolution, Window mode, Frame rate limit, V-sync), Graphics (Upscaling, Look, Shadow distance, Texture filtering), Gameplay (Field of view, Subtitles), Audio (Master volume, Music), Controls (Mouse sensitivity, Mouse acceleration, Vertical = horizontal, Invert mouse Y, Match sensitivity from). Each row is a whole-row target: the name with its help line, the control at the right, and a details fold with "Edit in the INI file instead" (a switch). Controls: select lists, segmented buttons, sliders with values, switches.

- Demo handlers: `A.gsOpen`, `A.gfxTog`, `A.gsHand`, `IN.gsRaw`, `A.gsSave`
- Stories: US-GAME-08, US-GAME-09
- Screenshots: `../design/screenshots/NN-game-options.png`

### F-GAME-03 Display and window mode

Display lists the primary display and the connected displays ("DELL U2720Q · 3840×2160", "LG 27GL850 · 2560×1440"). Resolution lists the sizes the chosen display supports; it reads "Uses the display's resolution" in Borderless. Window mode has three choices: Fullscreen, Borderless and Windowed. Each choice writes its INI keys (F-GAME-06).

- Demo handlers: `A.gsOpen`, `A.gfxSeg`, `IN.gfx`
- Stories: US-EXTRA-03, US-GAME-05, US-GAME-06
- Screenshots: `../design/screenshots/NN-game-window-mode.png`

### F-GAME-04 Frame rate limit and custom value

Frame rate limit lists 60, 90, 120, 144 and Off, and Custom…. Custom opens a field that takes whole numbers from 20 to 500; any other value is refused inline ("Use 20 to 500") and nothing is changed.

- Demo handlers: `IN.gfx` (the Custom… choice), `IN.gsCap`
- Stories: US-GAME-07
- Screenshots: `../design/screenshots/NN-game-frame-cap.png`

### F-GAME-05 Match mouse sensitivity from another shooter

In Controls, "Match sensitivity from" (help "Same mouse feel as your shooter") opens a fold with the game to copy from (a list of shooters), that game's sensitivity and DPI, and the result in this game's sensitivity. "Use this sensitivity" sets Mouse sensitivity to the match and turns off Mouse acceleration and sets Vertical = horizontal on.

- Demo handlers: `A.gsSensGame`, `A.gsSensUse`, `IN.gsSensIn`, `A.gsOpen`
- Stories: US-GAME-14, US-GAME-15, US-GAME-16
- Screenshots: `../design/screenshots/NN-game-match-sensitivity.png`

### F-GAME-06 INI files tab: lines and their owners

The INI files tab lists the lines of the game files (Fallout.ini, FalloutPrefs.ini, FalloutCustom.ini) in three groups: "Edited in INI" (editable text fields with the value), "Set in Options" (locked, with the tag "Set in Options" and "Open option" to jump to the control) and "Other lines" (no option; editable). A line edited by hand shows the tag "Edited in INI" on its option row, with "Open in INI" to jump there. Choosing an option again asks first: "Go back to the slider?" (or switch, list, buttons) with the INI value that is replaced, and "Keep INI value" or "Use slider".

- Demo handlers: `A.gsLine`, `A.gsGo`, `A.gsHand`, `A.gsHandOff`, `A.iniFile`, `IN.gsRaw`
- Stories: US-GAME-10, US-GAME-11, US-GAME-12
- Screenshots: `../design/screenshots/NN-game-ini-files.png`, `../design/screenshots/NN-game-go-back-confirm.png`

### F-GAME-07 Mod INI files

The segmented control "Mod files" lists the INI files of enabled mods (nvtf.ini, NVAC.ini, NMCSky.ini in the demo); with none it says "No enabled mod ships an INI.". A mod file is read only; its lines show "Overridden by <option>" with "Show" where a game option sets the same key. The mod's file follows the enabled mods.

- Demo handlers: `A.iniFile`, `A.gsGo`
- Stories: US-GAME-13
- Screenshots: `../design/screenshots/NN-game-mod-ini.png`

### F-GAME-08 Unsaved settings bar

After any change the floating bar reads "Unsaved settings" with Discard and "Save changes" (primary). It sits bottom right. Discard restores the saved values. Save changes keeps the new values for every profile. The demo raises a toast "Game settings saved" on save (DEMO-BUGS games 1).

- Demo handlers: `A.gsSave`, `A.gsDiscard`
- Stories: US-GAME-02, US-GAME-03, US-GAME-04
- Screenshots: `../design/screenshots/NN-game-unsaved.png`


## Collections (LISTS)

Sidebar MODS > Collections. A collection is a list of mods, with their groups, order and which are enabled, that the Toolbox installs in order from your downloads. Bundled: Beautiful, 332 mods, which needs Tale of Two Wastelands. Collections you imported or added from Nexus are listed beside it.

### F-LISTS-01 Collections page

Header "N collections". Sections: "Bundled with the Toolbox" (Beautiful: name, text, "Requires TTW", "332 mods", size), "From Nexus" (when there are any) and "My collections" (count; "No collections of your own yet." with Import a collection… and Import from Nexus… when empty). Rows are whole-row targets that open the collection. A banner shows a run that is going, stopped or finished ("Installing Beautiful · N of M", "Install of Beautiful stopped", "Beautiful is installed"). Action bar: Export profile…, Add from Nexus…, Import collection….

- Demo handlers: `A.nav`, `A.mlOpen`, `A.mlBack`, `A.mlImport`, `A.mlExport`, `A.nxcOpen`
- Stories: US-LISTS-01
- Screenshots: `../design/screenshots/NN-mod-lists-choose.png`, `../design/screenshots/NN-mod-lists-my-lists.png`

### F-LISTS-02 The collection page

Header card (name, text, "332 mods", size, "Requires TTW", "N enabled in <profile>"), four tiles ("Present", "Ready to install", "To download", "Disabled"; a mod the collection disables and whose file is not here counts only as disabled), search, filters, groups with "n of N present" and rows with number, name, where to get it, "Disabled" with its reason and a state. A row opens to file, size, place and note. Its enable switch turns the mod on or off for the current profile (F-LISTS-14). Back returns to Collections.

- Demo handlers: `A.mlOpen`, `A.mlRow`, `A.mlFold`, `A.mlModToggle`, `IN.mlq`, `A.mlFilt`, `A.mlMore`, `A.mlClear`
- Stories: US-LISTS-02
- Screenshots: `../design/screenshots/NN-mod-list-plan.png`

### F-LISTS-03 Search, filters and long lists

Search by name; filters `All`, `Ready`, `To download`, `Present`, `Disabled` with counts; at most 40 rows per group and 120 while filtering, then `Show N more`; `Clear filters`. 332 mods stay fast.

- Demo handlers: `IN.mlq`, `A.mlFilt`, `A.mlMore`, `A.mlClear`
- Stories: US-LISTS-03
- Screenshots: `../design/screenshots/NN-mod-list-plan-to-download.png`

### F-LISTS-04 Needs Tale of Two Wastelands

Banner "<collection> requires Tale of Two Wastelands" with "Install TTW first, then install the collection." (not installed) or "Enable TTW for this profile first." with the button "Enable TTW" (added, disabled here). Install is off until then.

- Demo handlers: `A.ttwStart`, `A.ttwToggle`
- Stories: US-LISTS-04
- Screenshots: `../design/screenshots/NN-mod-list-needs-ttw.png`

### F-LISTS-05 Install

The action bar's "Install" starts the install of the collection into the current profile: the mods are installed in list order, the ones the collection disables stay disabled, mods already there stay and nothing is removed, questions wait and plugins are sorted afterwards. Mods are added to the profile one by one; the run makes one version.

- Demo handlers: `A.mlInstall`, `mlDlg`
- Stories: US-LISTS-05
- Screenshots: `../design/screenshots/NN-mod-list-install-confirm.png`

### F-LISTS-06 Install progress

Stage (`Installing mods`, `Sorting the plugins`), `n of N`, the mod now installing, `about m min left`, a bar, `Cancel` in the action bar; the status line shows it everywhere; leaving and coming back keeps it going.

- Demo handlers: `mlStart`, `mlStep`, `A.mlCancel`
- Stories: US-LISTS-06
- Screenshots: `../design/screenshots/NN-mod-list-installing.png`

### F-LISTS-07 Install questions

A mod whose installer asks questions stays staged: its row shows "Asks questions" and `Answer…`. `Answer…` opens the install options dialog for each in turn with `n more mods after this`; `Skip this mod` leaves it staged.

- Demo handlers: `A.mlAsk`, `A.mlAskNext`, `A.mlAskSkip`
- Stories: US-LISTS-07
- Screenshots: `../design/screenshots/NN-mod-list-questions.png`

### F-LISTS-08 Downloads by hand

`Open page` or `Source link` (with the note of a by-hand mod); `Open next 10 pages`; `Waiting for the file` and `Watching your Downloads folder`; `Found the file`; a file with the right name and the wrong size or checksum is refused with its reason (`It was not used`) and `Open page again`; `Stop watching`.

- Demo handlers: `mlWatch`, `A.mlOpenPage`, `A.mlOpenTen`, `A.mlUnwatch`
- Stories: US-LISTS-08
- Screenshots: `../design/screenshots/NN-mod-list-waiting-for-file.png`, `../design/screenshots/NN-mod-list-wrong-file.png`

### F-LISTS-09 Done: what is still missing

`N mods installed, M disabled as the collection says`; `Still to download` (`Show`), `Waiting for your answers`, `Failed` (`Retry all`), `Plugins: Sorted`; `Done`.

- Demo handlers: `mlRunCard`
- Stories: US-LISTS-09
- Screenshots: `../design/screenshots/NN-mod-list-done.png`

### F-LISTS-10 Stop and resume

`Install stopped at n of N` with the reason (`You cancelled it`, `The Toolbox was closed`), `Discard`, `Resume`; mods installed so far stay; a run that was going at a restart comes back stopped.

- Demo handlers: `A.mlResume`, `A.mlDiscard`, `mlAfterLoad`
- Stories: US-LISTS-10
- Screenshots: `../design/screenshots/NN-mod-list-stopped.png`

### F-LISTS-11 Install errors

`Not enough space to go on` (names the mod and the space it needs; `Copy details`, `Free up space…`, `Try again`); a failed mod does not stop the run (`Failed` with its reason, `Retry`, `Skip`); `The Instance is in use` while the game runs.

- Demo handlers: `A.mlRetry`, `A.mlSkip`, scenarios `mlDisk`, `mlFail`
- Stories: US-LISTS-11
- Screenshots: `../design/screenshots/NN-mod-list-error-disk.png`, `../design/screenshots/NN-mod-list-failed-mod.png`, `../design/screenshots/NN-mod-list-instance-in-use.png`

### F-LISTS-12 A collection in setup

The profile step has the cards of F-SETUP-07: the three examples, Empty and Import a collection. Beautiful and the other examples with mods are followed by the Mods step (F-SETUP-11); Import a collection imports its file there.

- Demo handlers: `A.wizProf`, `A.wizFinish`
- Stories: US-LISTS-12
- Screenshots: `../design/screenshots/NN-wizard-6-profile-with-lists.png`

### F-LISTS-13 Add from Nexus

Action bar "Add from Nexus…" and, in an empty "My collections", "Import from Nexus…". Dialog "Add from Nexus": "Paste the link of a collection from Nexus Mods." with the field "Collection link" (placeholder nexusmods.com/games/newvegas/collections/…), "Use an example link" and Check (disabled while empty). Errors: "This is not a link to a New Vegas collection on Nexus Mods" and "“<name>” is already in Collections". Check shows "Checking the link" ("Asking Nexus Mods", "Nothing changes until you choose.") and then the preview: curator, revision, mods in groups, size, and downloads ("Automatic with your Premium account", or "By hand. The Toolbox picks the files up."). "Add it as" chooses "New profile with everything enabled" (with the name of the profile, which must be unique) or "Add to <profile>". The note says it downloads, installs, sorts the load order and builds the LOD with the default settings. A collection that needs TTW says so, and Add collection is off until TTW is installed. "Add collection" starts the run (F-LISTS-06); the collection then lists under "From Nexus".

- Demo handlers: `A.nxcOpen`, `IN.nxcLink`, `A.nxcSample`, `A.nxcCheck`, `A.nxcMode`, `IN.nxcNm`, `A.nxcBack`, `A.nxcGo`, `A.nxcCancel`, `A.nxcContinue`, `A.nxcUpdate`
- Stories: US-NEXUS-04, US-LISTS-13
- Screenshots: `../design/screenshots/NN-nexus-add-link.png`, `../design/screenshots/NN-nexus-add-preview.png`

### F-LISTS-14 Enable a collection for the current profile

The collection page's "Enable all for <profile>" button enables every installed mod of the collection that is not yet enabled in the current profile, in one change ("<collection>: N mods enabled"; undoable). It is disabled, with the tooltip "No mod of this collection is installed yet", when none is installed, and when all are enabled already. Each row's switch enables or disables that one mod for the current profile. The count line reads "N enabled in <profile>".

- Demo handlers: `A.mlAllOn`, `A.mlModToggle`
- Stories: US-LISTS-02, US-LISTS-05
- Screenshots: `../design/screenshots/NN-mod-list-enable-all.png`


## Nexus Mods key

Settings > `Nexus Mods`. The demo has no registration or sign-in flow and invents none.

### F-NEXUS-01 Key field

Section `Nexus Mods` (folded by default; its header shows `No key`, `Premium`, `Free`, `Refused`, `Not checked` or `Key saved`). `Nexus key` with a masked field, `Get your key` (external link) and `Save`; `Saving…` then `Checking…`. A saved key shows dots only and is never shown again.

- Demo handlers: `nxSettings`, `A.nxSave`, `A.nxLink`
- Stories: US-NEXUS-01
- Screenshots: `../design/screenshots/NN-nexus-no-key.png`, `../design/screenshots/NN-nexus-premium.png`

### F-NEXUS-02 Check result

Premium (`Premium`, account name, `450 requests left this hour, 19,400 today`; collections download automatically), Free (`Free`, `By hand`), refused and no connection both show `Not checked` (a warning, as in the app) with the reason under Account (`Nexus refused this key. Replace it, or remove it.` or `No connection to Nexus. The key is kept.`; `Check` again). With no keyring the Save button says `Save in a file`.

- Demo handlers: `nxCheck`, `nxOutcome`
- Stories: US-NEXUS-02
- Screenshots: `../design/screenshots/NN-nexus-premium.png`, `../design/screenshots/NN-nexus-free.png`, `../design/screenshots/NN-nexus-refused.png`, `../design/screenshots/NN-nexus-offline.png`

### F-NEXUS-03 Where it is kept

`Kept in`: `Your system keyring`; `A private file only you can read` (`This computer has no keyring`); `The NEXUS_API_KEY setting of this computer` (`Change it where it is set`; Replace and Remove are off).

- Demo handlers: `nxKept`, scenarios `nxNoRing`, `nxEnv`
- Stories: US-NEXUS-03
- Screenshots: `../design/screenshots/NN-nexus-private-file.png`, `../design/screenshots/NN-nexus-environment.png`

### F-NEXUS-04 Replace and remove

`Replace` shows the field and focuses it; `Remove…` asks `Remove the Nexus key?` (`Files you downloaded stay.`).

- Demo handlers: `A.nxReplace`, `A.nxRemove`, `A.nxRemoveOk`
- Stories: US-NEXUS-03
- Screenshots: `../design/screenshots/NN-nexus-remove-confirm.png`

### F-NEXUS-05 Prompt on a collection

A collection with Nexus mods to get and no key: `Add your Nexus key` with `Not now` and `Add key…` (a small dialog: masked field, `Saving the key`, `Checking it with Nexus`, the result). The Mods step of setup (F-SETUP-11) shows the same field.

- Demo handlers: `nxPrompt`, `A.nxKeyDlg`
- Stories: US-NEXUS-04
- Screenshots: `../design/screenshots/NN-mod-list-key-prompt.png`

### F-NEXUS-06 Free accounts

One clear path: `Free account: download by hand` (once), `Open page`, download, the Toolbox picks the file up. No `Download` button for a free account. The `nxm://` link path is not designed here (#686).

- Demo handlers: `nxPrompt`
- Stories: US-NEXUS-04
- Screenshots: `../design/screenshots/NN-nexus-free.png`

### F-NEXUS-07 Automatic downloads (Premium)

On a collection with a Premium key, `Download N mods` (up to 20 at a time) starts a queue with `Downloading`, `n of N`, the mod, `MB/s`, size so far and total, `about … left`, the next three as `Queued`, `Pause`, `Resume download`, and at the end `N files downloaded and checked` with `Install…`. A run going at a restart comes back as `Download stopped at n of N` with `Resume`.

- Demo handlers: `nxCard`, `nxStep`, `A.nxGoDl`, `A.nxPause`, `A.nxResume`
- Stories: US-NEXUS-05
- Screenshots: `../design/screenshots/NN-mod-list-download-running.png`

### F-NEXUS-08 Download problems

A damaged file (`The file was damaged. Downloading it again`), the request limit (`Nexus limit reached`, `continues at 14:00, in about 38 min`, `Check again`), Premium ended or the key removed during a run (the run stops, says how many are done and that the rest is by hand, `Copy details`).

- Demo handlers: scenarios `nxBad`, `nxLimit`, `nxEnd`; `A.nxRemoveOk`
- Stories: US-NEXUS-06
- Screenshots: `../design/screenshots/NN-mod-list-download-damaged.png`, `../design/screenshots/NN-mod-list-download-limit.png`, `../design/screenshots/NN-mod-list-download-premium-ended.png`


## Import and export

`Import collection…` and `Export profile…` on the Collections page. A collection is read from a TOML file and exported as one; only references are written, never a mod file.

### F-IMPORT-01 Pick a file

`Import a collection`: pick a file from the Downloads list, `Browse…`, or drop one; `Checking the collection` while it is read ("Reading <file>"). Only a small part of TOML is read, at most 2 MB and 2000 mods. Everything from the file is shown as plain text.

- Demo handlers: `A.mlImport`, `tomlParse`, `mlReadFile`
- Stories: US-IMPORT-01
- Screenshots: `../design/screenshots/NN-import-pick.png`, `../design/screenshots/NN-import-html-name.png`

### F-IMPORT-02 Preview

Name, text, mods, groups, where they come from, what is disabled, how many the profile has; `Nothing has changed yet`; `Back`, `Keep in My collections`, `Install now…`.

- Demo handlers: `mlDlgImport`, `A.mlKeep`
- Stories: US-IMPORT-01
- Screenshots: `../design/screenshots/NN-import-preview.png`

### F-IMPORT-03 Errors in plain words

Not TOML (with the line), another schema version, another game, an empty file, a file too big (its size, or more than 2000 mods), and broken rules: all of them listed, each with its mod. `Copy details`, `Pick another`, `Close`. The rules are those of `ModList::problems`.

- Demo handlers: `mlReadList`
- Stories: US-IMPORT-02
- Screenshots: `../design/screenshots/NN-import-error-not-toml.png`, `../design/screenshots/NN-import-error-schema.png`, `../design/screenshots/NN-import-error-game.png`, `../design/screenshots/NN-import-error-rules.png`, `../design/screenshots/NN-import-error-empty.png`, `../design/screenshots/NN-import-error-big.png`

### F-IMPORT-04 Same name

`<name> is already in the Toolbox`: `Replace it` or `Keep both` (the new one is `<name> 2`); a bundled collection can only be kept beside.

- Demo handlers: `A.mlDup`, `mlSave`
- Stories: US-IMPORT-03
- Screenshots: `../design/screenshots/NN-import-duplicate.png`

### F-IMPORT-05 Needs TTW

`It requires Tale of Two Wastelands`; `Install now…` is off ("Enable TTW for this profile to install it." when TTW is installed); `Keep in My collections` works.

- Demo handlers: `mlDlgImport`
- Stories: US-IMPORT-04
- Screenshots: `../design/screenshots/NN-import-needs-ttw.png`

### F-IMPORT-06 My collections

Kept collections, listed after the bundled one; a collection with no mods says `This list has no mods`.

- Demo handlers: `mlChoose`
- Stories: US-IMPORT-05
- Screenshots: `../design/screenshots/NN-mod-lists-my-lists.png`, `../design/screenshots/NN-mod-list-empty.png`

### F-IMPORT-07 Remove a collection

`Remove collection…` asks `Remove “<name>”?`: `Mods you installed from it stay installed.`

- Demo handlers: `A.mlRemove`, `A.mlRemoveOk`
- Stories: US-IMPORT-05
- Screenshots: `../design/screenshots/NN-mod-lists-my-lists.png`

### F-IMPORT-08 Export a profile

What goes in (mods and order, which are enabled, plugin names, Nexus ids), what stays out (mod files, game files), `n mods without a Nexus id` that become `by hand`, the name, `New Vegas` or `With TTW`, where it is saved, `Writing the collection`, `Saved` (`Only references are in it, never a mod file.`), `Add to My collections`.

- Demo handlers: `A.mlExport`, `A.mlExpGo`, `mlFromProfile`
- Stories: US-IMPORT-06
- Screenshots: `../design/screenshots/NN-export-form.png`, `../design/screenshots/NN-export-done.png`

## Other things raul does

The functions of `COMMANDS.md` that the demo shows and a player needs.

### F-EXTRA-01 Add-ons made by raul

Raul installs `Raul Small Lamp Glow` right above Street Lights TTW when that is installed; the row is tagged `Made by raul`; disabled it stays disabled; removed it is not installed back.

- Demo handlers: `addonAfter`, `CAT.rlg`
- Stories: US-EXTRA-01
- Screenshots: `../design/screenshots/NN-addon-made-by-raul.png`

### F-EXTRA-02 File conflicts

A mod's details have `Conflicts`: how many files another mod also has, and which of the two wins (the later one).

- Demo handlers: `confRows`
- Stories: US-EXTRA-02
- Screenshots: `../design/screenshots/NN-mod-conflicts.png`

### F-EXTRA-04 Copy details

`Copy details` on the errors: the damaged archive, a failed play check, a failed update, a failed collection install, a refused import, a stopped download. One fixed shape (`What`, `Error`, `Detail`, `raul`, `System`); toast `Details copied`.

- Demo handlers: `A.copyDetails`
- Stories: US-EXTRA-04
- Screenshots: `../design/screenshots/NN-mod-list-error-disk.png`

### F-EXTRA-05 Bug report

Settings > Advanced `Make a bug report…`: what goes in, what stays out (game files, the Nexus key), `Hide mod and plugin names`, `Saved` with `Nothing was sent.`

- Demo handlers: `A.bundleOpen`, `A.bundleGo`
- Stories: US-EXTRA-05
- Screenshots: `../design/screenshots/NN-bug-report.png`

### F-EXTRA-06 Watch Downloads for the TTW file

The TTW installer file row of F-TTW-03: `Browse…`, `Find it for me`, `Watch Downloads` (`Waiting for the file`, then `Found`); `Next` waits for it.

- Demo handlers: `A.ttwFind`
- Stories: US-EXTRA-06
- Screenshots: `../design/screenshots/NN-ttw-watch.png`

### F-EXTRA-07 Go back to the previous Toolbox version

System, after an update: "Go back to <version>…" asks first (profiles, mods and settings stay; the update is offered again).

- Demo handlers: `A.tbBack`, `A.doTbBack`
- Stories: US-EXTRA-07
- Screenshots: none

### F-EXTRA-08 The generated LOD group on Installed

Installed shows a group "Generated LOD" once LOD is built: its count, and the row "Generated LOD (<profile>)" with the tag `Generated`, `LOD out of date` (the mods changed since the build) or `LOD may be out of date` (the quality changed), a switch to enable or disable it, and the build time ("15:10"). It is not counted as a mod and is hidden while searching or filtering. Details: what it is (made by LOD generation; not checked for updates; its file conflicts are expected, it is meant to win them; a new run replaces it and keeps its place and whether it is enabled), when it was made, `Regenerate…` (opens LOD), `Delete…` (asks: it leaves the list, files go to the trash, the next run makes it again on top and enabled). Disabled says `It is disabled. A new run keeps it disabled.`

- Demo handlers: `genRow`, `A.genToggle`, `A.genDelete`, `A.doGenDelete`, `A.lodManage`
- Stories: US-EXTRA-08
- Screenshots: `../design/screenshots/NN-mods-generated-lod.png`, `../design/screenshots/NN-mods-generated-lod-stale.png`, `../design/screenshots/NN-mods-generated-lod-off.png`

### F-EXTRA-09 Import a Mod Organizer 2 profile

`raul setup --import-mo2`: on the setup's profile step, `Coming from Mod Organizer 2?` with `Import a profile…`. The dialog picks the MO2 folder, the profile when there are several (raul asks for a name then), and `Copy every file` (disabled: hard links where possible). MO2 is only read. Progress: Reading the profile, Checking that the three profile files agree, Copying the profile files, Mirroring the mod folders (n of N). Result: mod folders, how many are enabled, plugins in the load order and active, hard-linked and copied files, and what was left out with its severity and code. Refusals before anything is written: not an MO2 instance, no profile, the new Instance would lie inside the MO2 instance. The files disagree: every finding is shown and nothing is written. A step fails: the new Instance is removed again. `Use this profile` makes it the starting profile; the folders in the demo are samples with no real mod names.

- Demo handlers: `A.mo2Open`, `A.mo2Sel`, `A.mo2Copy`, `A.mo2Go`, `A.mo2Cancel`, `A.mo2Again`, `A.mo2Use`
- Stories: US-EXTRA-09
- Screenshots: `../design/screenshots/NN-wizard-6-mo2-link.png`, `../design/screenshots/NN-mo2-pick.png`, `../design/screenshots/NN-mo2-importing.png`, `../design/screenshots/NN-mo2-done.png`, `../design/screenshots/NN-mo2-disagree.png`, `../design/screenshots/NN-mo2-error.png`, `../design/screenshots/NN-mo2-failed.png`, `../design/screenshots/NN-wizard-6-mo2-imported.png`


## Renumbered, moved and removed ids

| Id | Change |
|---|---|
| F-EXTRA-03 | Removed. Window mode is F-GAME-03. |
| F-SETTINGS-03 | Removed. Game settings are a page of their own (F-GAME-01 to F-GAME-08); they are global, not per profile. |
| F-MODS-03 | Was "Built-in engine section"; now a group with the same behaviour. |
| F-MODS-05 | Was "TTW row"; now the Tale of Two Wastelands group with its parts. |
| F-VERS-04 | Was "Save a version" with the bar "Changed since <name>"; now the changes bar (F-VERS-04) and the save dialogs (F-VERS-05, F-VERS-06). |
| F-LISTS-* | Collections is a page of its own. The notes on work not done yet are removed; what the demo shows is described. |
| F-IMPORT-* | The old name is now "collection" and "My lists" is "My collections". |
| F-NEXUS-07, F-NEXUS-08 | Shown in the demo as working on a collection; the notes on work not done yet are removed. |
| F-SYSTEM-02 | Six part rows are not shown any more; the Toolbox row stands for the Toolbox and its parts. |
| F-SYSTEM-03 | The Toolbox is updated from its own row; "Update all" (F-SYSTEM-06) runs the Toolbox and engine updates. |
| F-DOCTOR-02 | The fourth group is "This profile" (LOD, This version, Tale of Two Wastelands); "Mod setup" is gone. |
| F-HOME-02 | Shown on Installed, Load order and Versions (was Mods and Load order). |
| F-OVERLAY-08 | Palette lists the thirteen pages and the collection actions; the old name of a collection is gone. |
| F-SETUP-07 | Cards are the three examples, Empty and Import a collection. |

New in this revision: F-SETUP-11, F-TEST-07, F-VERS-05, F-VERS-06, F-VERS-07, F-LOD-07, F-SYSTEM-06, F-GAME-01 to F-GAME-08, F-LISTS-13, F-LISTS-14.

## Appendix B: review points that were dropped

| Point | Reason dropped |
|---|---|
| System badge has no colour ("neutral icon") | It uses the default badge style, which is blue (info); the walk-through shows a blue badge. |
| "Ctrl+Shift+D opens the scenario panel" as an app shortcut | Demo scaffolding only (Appendix C). |
| Header warning and error chips on the log jump into the filtered log | Wrong: the chips are static counts; the jump is the "Show in log" button on a crashed stability result (F-TEST-06). |
| "Group header keeps the same colour when selected" | Not found in `style.css`; group header focus uses the same tint as other section headers. |
| "Quit confirm only when jobs run" (draft) vs "always" | Both checked: the demo always asks. Kept as demo behaviour, with the text "Running jobs stop." The app should ask when jobs run and may skip the dialog otherwise (decision in DEMO-BUGS shell 1). |
| Review point that Installed "Up/Down" are a separate function from Alt+Up/Down | Merged: same move, two inputs (F-MODS-08, F-ACCESS-03). |

## Appendix C: demo only, not part of the product

- Scenario panel (`A.scen`, `A.scenClose`, `A.scenHistory`, `A.scenTtwUpd`, Ctrl+Shift+D) that fakes states: game missing, engine damaged, low space, update failing, crashes. The app needs its own way to reach these states in tests (fake service), not a panel.
- Example data (mods, plugins, places, benchmark history, "example runs") and pictures drawn as vector art (`../design/demo/src/art.js`). The System parts data (`PARTS` in `data.js`) is kept by the demo but not shown.
- Hard-coded strings (versions, counts) listed in DEMO-BUGS pages 5.
- Mock job durations: find 1.5 s; engine 4.2 s (fails at 40 % once); TTW 6 s in the wizard and 8 s from Installed; LOD build 6 s (wizard) and 9 s (page); stability 9 s; benchmark 6 s; pictures 5 s; play checks 8 x 380 ms; starting 1.5 s; repair 3 s; update 7 s. Real durations come from the work.
- Persistence to browser storage (`core.js`); the app persists to its own state files.
- Ids of the example profiles, versions and their dates change on every fresh load (the demo seeds them from the clock), so pictures and walk-throughs must not depend on them.
