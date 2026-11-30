# Use cases

End-to-end use cases built from the user stories in `stories/`. Each lists its story ids; the Gherkin scenarios of a story carry the same id as a tag (for example `@US-START-02` in `features/start.feature`). The same story can sit in more than one use case.
Function ids (F-...) for each story are in `FUNCTIONALITY.md`.

| Use case | Stories |
|---|---|
| UC-1 First start to first play | 20 |
| UC-2 Install and organise mods | 20 |
| UC-3 Organise with groups | 7 |
| UC-4 Change the load order | 9 |
| UC-5 Keep a stable setup | 14 |
| UC-6 Manage profiles | 8 |
| UC-7 Save and revert versions | 14 |
| UC-8 Build and maintain LOD | 12 |
| UC-9 Add or update Tale of Two Wastelands | 9 |
| UC-10 Update | 7 |
| UC-11 Troubleshoot | 11 |
| UC-12 Collections | 29 |
| UC-13 Game settings | 16 |
| UC-14 Settings, display and keyboard | 22 |

## UC-1 First start to first play

A new player sets up the game, engine, optional TTW, a starting profile, its mods and LOD, lands on Home and plays.

Feature files: `features/lists.feature`, `features/start.feature`

- US-START-01: First launch and welcome
- US-START-02: Find the game (found, not found, wrong folder, browse)
- US-START-03: Choose a storage folder
- US-START-04: Install the engine (and retry after failure)
- US-START-05: Tale of Two Wastelands: now, later, or skip
- US-START-06: Pick a starting profile
- US-START-07: First LOD: quality, build now or later
- US-START-08: Finish setup into Home
- US-START-09: Setup stage kept after reload
- US-START-11: Home status card, version and checks
- US-START-12: Home after skipping optional steps
- US-START-13: Play with checks: pass, warnings, cancel, Play anyway
- US-START-15: Running, Stop and playtime
- US-START-16: Top bar from Home
- US-START-17: Settings: Start setup again
- US-START-18: Finish setup with the collection's mods still to install
- US-START-19: A default setup gives the Beautiful profile the whole collection
- US-LISTS-12: Start from a collection in setup
- US-LISTS-13: Mods step of a collection profile in setup
- US-EXTRA-09: Import a Mod Organizer 2 profile in setup

## UC-2 Install and organise mods

Install an archive with options, find it, enable or disable it, move it, delete it.

Feature files: `features/lists.feature`, `features/mods.feature`

- US-MODS-01: Search the installed mods
- US-MODS-02: Filter the installed mods
- US-MODS-03: See the built-in engine group
- US-MODS-04: See a mod's bundled plugins
- US-MODS-14: Switch a mod off and undo it from the page header
- US-MODS-15: Open and close a mod's details
- US-MODS-16: Move a mod up or down
- US-MODS-17: Drag a mod into another group
- US-MODS-18: Choose a mod's group in its details
- US-MODS-19: Remove a mod from all profiles
- US-MODS-23: A removal says so with an Undo toast, a switch does not
- US-MODS-24: An empty profile tells me to install a mod
- US-MODS-26: Install a mod with install options and review it
- US-MODS-27: A plain archive skips the options and Browse explains itself
- US-MODS-28: See a broken archive
- US-MODS-29: Cancel an install in progress
- US-MODS-30: Find a mod with Ctrl K and jump to it
- US-MODS-31: Installed has no tabs; the other mod pages are in the MODS group
- US-EXTRA-01: Add-ons made by raul
- US-EXTRA-02: See file conflicts

## UC-3 Organise with groups

Create, rename, delete, fold, move and drag groups; enable or disable a whole group.

Feature files: `features/mods.feature`

- US-MODS-07: Create a group
- US-MODS-08: Rename a group
- US-MODS-09: Delete a group keeps its mods
- US-MODS-10: Fold a group and switch all of its mods
- US-MODS-11: Move a group up and down
- US-MODS-12: Reorder groups by dragging
- US-MODS-13: Close the group options menu

## UC-4 Change the load order

Read the order, enable or disable plugins, preview and apply a sort, move plugins by keyboard, undo.

Feature files: `features/lists.feature`, `features/mods.feature`, `features/pages.feature`

- US-PAGES-01: See the load order status and what needs fixing
- US-PAGES-02: Search plugins
- US-PAGES-03: Show only out-of-order plugins
- US-PAGES-04: Turn a plugin off and undo it from the page header
- US-PAGES-05: Preview a sort and cancel it
- US-PAGES-06: Apply a sort
- US-PAGES-07: Move a plugin with Alt+Down
- US-MODS-20: See a missing master
- US-EXTRA-07: Lock a plugin, undo a LOD setting, go back a Toolbox version

## UC-5 Keep a stable setup

Test the setup, benchmark it, take location pictures, read the log, forget or keep stable versions, revert to the last stable one.

Feature files: `features/mods.feature`, `features/start.feature`, `features/tests.feature`, `features/versions.feature`

- US-TESTS-01: Run a stability test and see it pass
- US-TESTS-02: Cancel a running stability test
- US-TESTS-03: A stability test that crashes
- US-TESTS-04: Forget a known stable setup
- US-TESTS-05: A changed setup is untested again
- US-TESTS-06: Run and cancel a benchmark
- US-TESTS-07: Take pictures and compare side by side
- US-TESTS-08: Pick a place, search, and choose the world
- US-TESTS-09: Zoom and reset a picture
- US-TESTS-10: Read and filter the log
- US-TESTS-13: Home banner runs the test on Stability tests
- US-MODS-22: Respond to an untested change
- US-START-10: Home stability banner
- US-VERS-09: Revert to the last stable version from the banner

## UC-6 Manage profiles

Create, duplicate, rename, delete and switch profiles; know what is shared.

Feature files: `features/mods.feature`, `features/pages.feature`, `features/tests.feature`, `features/versions.feature`

- US-TESTS-14: Create a profile with a name in use
- US-TESTS-15: Duplicate a profile
- US-TESTS-16: Rename a profile
- US-TESTS-19: Installed mods are shared between profiles
- US-MODS-25: A new profile starts with every mod disabled
- US-PAGES-08: Switch profile from the top bar
- US-VERS-12: Deleting a profile says what goes and what stays
- US-VERS-13: Delete is disabled for the only profile

## UC-7 Save and revert versions

A change is a version only when saved; view, save, create, revert, go forward, delete.

Feature files: `features/mods.feature`, `features/versions.feature`

- US-VERS-01: A change is not a version until I save it
- US-VERS-02: View changes lists what changed in sections
- US-VERS-03: Undo one change in the dialog, then discard the rest
- US-VERS-04: Save the changes into the current version
- US-VERS-05: Create a new version with a name
- US-VERS-06: Read the Versions page
- US-VERS-07: Revert to an older version
- US-VERS-08: Go back to a later version
- US-VERS-10: Deleting a version says what goes and what stays
- US-VERS-11: The current version cannot be reverted to or deleted
- US-VERS-14: Version sizes add up the LOD once
- US-VERS-16: The changes bar shows on the pages where changes can be made
- US-MODS-21: See the Installed badge appear and clear
- US-MODS-22: Respond to an untested change

## UC-8 Build and maintain LOD

See the LOD state, pick a quality, fine-tune, build with progress, stop, rebuild when out of date, reuse a matching build.

Feature files: `features/lists.feature`, `features/mods.feature`, `features/pages.feature`, `features/versions.feature`

- US-PAGES-09: See whether LOD is built and current
- US-PAGES-10: Build LOD with progress
- US-PAGES-11: Stop a LOD build after confirming
- US-PAGES-12: LOD goes out of date after a quality or mod change
- US-PAGES-13: Choose a quality preset
- US-PAGES-14: Fine-tune each control and reset
- US-PAGES-15: Open LOD details
- US-PAGES-33: Advanced LOD settings behind a warning
- US-PAGES-35: LOD is managed from Installed
- US-MODS-32: The generated LOD is a group row in Installed
- US-EXTRA-08: See the generated LOD on Mods
- US-VERS-15: A LOD build that matches another one is reused

## UC-9 Add or update Tale of Two Wastelands

Add it from Installed, Home or Settings; enable or disable it and its DLC per profile.

Feature files: `features/lists.feature`, `features/mods.feature`, `features/pages.feature`

- US-PAGES-16: Start TTW from Installed and see Fallout 3 found
- US-PAGES-17: Fallout 3 not found: Find, then Browse
- US-PAGES-18: TTW installer file and the TTW download page
- US-PAGES-19: Install is blocked on low disk space
- US-PAGES-20: Install TTW with progress, cancel and finish
- US-MODS-05: Turn Tale of Two Wastelands off and check for an update
- US-MODS-06: Install Tale of Two Wastelands when it is not installed yet
- US-MODS-33: The Tale of Two Wastelands group lists its DLC switches
- US-EXTRA-06: Find the TTW file in Downloads

## UC-10 Update

Open System, see what changes per part, update with progress, handle a failure, use or remove an engine build, update the LOOT sorting rules.

Feature files: `features/pages.feature`

- US-PAGES-21: Check for updates when System opens
- US-PAGES-22: See what an update changes, per part
- US-PAGES-23: Update Raul's Toolbox with progress
- US-PAGES-24: Update fails, then retry works
- US-PAGES-25: Use or remove an engine build, with confirm
- US-PAGES-26: Update the LOOT sorting rules
- US-PAGES-34: Update the engine on its own

## UC-11 Troubleshoot

Play stopped by a failed check, missing master, crash in a stability test, damaged engine, Doctor checks, the log, a bug report.

Feature files: `features/lists.feature`, `features/mods.feature`, `features/pages.feature`, `features/start.feature`, `features/tests.feature`

- US-START-14: Play stopped by a failed check
- US-MODS-20: See a missing master
- US-MODS-21: See the Installed badge appear and clear
- US-TESTS-03: A stability test that crashes
- US-TESTS-10: Read and filter the log
- US-PAGES-27: Run the checks and read the results
- US-PAGES-28: Repair a damaged engine from Doctor
- US-PAGES-24: Update fails, then retry works
- US-START-04: Install the engine (and retry after failure)
- US-EXTRA-04: Copy details on an error
- US-EXTRA-05: Make a bug report

## UC-12 Collections

Choose a collection, see its plan, install it, download by hand or with a Nexus key, resume, import and export collections.

Feature files: `features/lists.feature`

- US-LISTS-01: Choose a collection
- US-LISTS-02: See what a collection has and what it lacks
- US-LISTS-03: Find a mod in a long collection
- US-LISTS-04: A collection that needs Tale of Two Wastelands
- US-LISTS-05: Know what an install changes
- US-LISTS-06: Watch an install and come back to it
- US-LISTS-07: Answer install questions, one mod after another
- US-LISTS-08: Download by hand and let the Toolbox pick the file up
- US-LISTS-09: See what is still missing when it is done
- US-LISTS-10: Pick an install up again after a stop or a restart
- US-LISTS-11: Understand an install error
- US-LISTS-12: Start from a collection in setup
- US-LISTS-13: Mods step of a collection profile in setup
- US-LISTS-14: Add a collection from a Nexus link
- US-LISTS-15: Add a Nexus collection without Premium
- US-LISTS-16: Update a collection from Nexus
- US-LISTS-17: Enable a collection's mods for the current profile from its list
- US-NEXUS-01: Save a Nexus key
- US-NEXUS-02: Know what the check says
- US-NEXUS-03: Replace or remove the key
- US-NEXUS-04: Be asked for the key where a collection needs it
- US-NEXUS-05: Download a collection's files automatically with Premium
- US-NEXUS-06: Understand download problems
- US-IMPORT-01: Import a collection from a file
- US-IMPORT-02: Understand why a file is refused
- US-IMPORT-03: A collection with the same name
- US-IMPORT-04: A collection that needs TTW
- US-IMPORT-05: Remove a collection of my own
- US-IMPORT-06: Export a profile as a collection

## UC-13 Game settings

Game settings are one set for every profile, kept as a draft until Save changes; options and INI files.

Feature files: `features/game-settings.feature`

- US-GAME-01: Open Game settings and see its options
- US-GAME-02: Game settings are one set for every profile
- US-GAME-03: Changes wait in the unsaved settings bar until I save them
- US-GAME-04: Choosing the saved value again clears the bar
- US-GAME-05: Display and resolution
- US-GAME-06: Borderless window mode uses the display's resolution
- US-GAME-07: A custom frame rate limit
- US-GAME-08: The graphics, gameplay, audio and controls rows
- US-GAME-09: Edit an option in the INI file instead
- US-GAME-10: The INI files tab shows the game's files as lines
- US-GAME-11: Edit a line in the INI file
- US-GAME-12: Jump between an option and its INI line
- US-GAME-13: Mod INI files are read only
- US-GAME-14: Match the mouse feel of another shooter
- US-GAME-15: Match sensitivity says when the slider cannot reach the value
- US-GAME-16: Match sensitivity is blocked when the INI sets mouse sensitivity

## UC-14 Settings, display and keyboard

Storage and cache, appearance, shortcuts, search, dialogs, toasts, window and words.

Feature files: `features/lists.feature`, `features/pages.feature`, `features/shell.feature`

- US-PAGES-30: Storage folder and download cache
- US-PAGES-31: Appearance switches apply at once
- US-PAGES-32: Updates setting, TTW row and start setup again
- US-EXTRA-03: Window mode
- US-SHELL-01: Walk every page by keyboard
- US-SHELL-02: Search or go to with Ctrl K
- US-SHELL-03: Shortcuts sheet
- US-SHELL-04: Quit confirm from the window close button
- US-SHELL-05: Dialogs: placement, focus, Escape, Enter, scrim
- US-SHELL-06: Menus: arrows, Escape, Tab
- US-SHELL-07: Toasts only for background work, errors and undoable removals
- US-SHELL-08: Whole-row click targets
- US-SHELL-09: Floating action bar
- US-SHELL-10: Reduce motion (OS setting and in-app switch)
- US-SHELL-11: High contrast and Larger text
- US-SHELL-12: Window size and maximised
- US-SHELL-13: Alignment of card headers and rows
- US-SHELL-14: Sidebar badges
- US-SHELL-15: Arrow keys in the folder picker and Alt+Up/Down moves
- US-SHELL-16: Profile and Play live only in the top bar
- US-SHELL-17: Sidebar groups PLAY, MODS and SYSTEM
- US-SHELL-18: Words used in the interface
