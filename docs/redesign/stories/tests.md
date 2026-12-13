# User stories: tests (Stability tests, Benchmarks, Side by side, log, profiles)

Source: the clickable demo (index.html built from src/): `pages.js` (PAGES.stab, PAGES.bench, PAGES.pics, testParts,
testLog), `actions.js` (stabGo, benchGo, picsGo, cancelJob, profMenu), `overlays.js` (name dialogs, menus).
Gherkin: `redesign/features/tests.feature`. Versions (revert, save, delete) are in `versions.md`.

Setup used: profile Beautiful (the 332-mod collection, enabled mods in the Installed page), setup finished.
Screens marked (new) are not captured yet.

### US-TESTS-01 Run a stability test and see it pass
As a modder, I want to run the 20-minute stability test on this exact setup and see that it passed.
Acceptance:
- On "Stability tests" the header shows the run count and, when the setup is tested, the chip "Tested stable"; otherwise "Not tested yet".
- The section "Stability test" reads "This version passed a stability test." or "This version has not been tested yet."
- "Run stability test" shows "Loading cells · <n> of 40" with the percentage, "about N min left" and "crashes 0", the progress bar and a "Cancel" button beside it; the note "Loads 40 places, travels, about 20 min" and the known stable versions show when no test runs.
- Passing shows the toast "Stability test passed. This setup is now Tested stable" and a row "Passed" with "40 cells", "20 min" and the hitch count.
- The setup is added to "Known stable versions".
Screens: 60-stab-idle (new), 61-stab-running (new), 62-stab-passed (new)
Demo handlers: A.stabGo, job('stab:…'), commit

### US-TESTS-02 Cancel a running stability test
As a modder, I want to stop a test that I do not need any more.
Acceptance:
- "Cancel" stops the run; no toast is shown and no run is added to the history.
Screens: 63-stab-cancelled (new)
Demo handlers: A.cancelJob

### US-TESTS-03 A stability test that crashes
As a modder, I want a crash to point me at the log.
Acceptance:
- The toast "Stability test crashed in Freeside. See the log" appears.
- A row "Crashed" shows "in Freeside after <n> min" and the button "Show in log".
- The full log opens with the filter "Errors" selected.
Screens: 64-stab-crashed (new)
Demo handlers: A.stabGo (fail), U.logF

### US-TESTS-04 Forget a known stable setup
As a modder, I want to remove an old stable setup from the list.
Acceptance:
- "Known stable versions · <n>" opens a list; each entry shows its mod count, "+ TTW" when TTW is on, "Passed <date>" and "Matches now" for the current setup.
- "Forget" removes the entry with no toast; an empty list reads "None yet. A passed test adds the setup here."
Screens: 65-stable-forget (new)
Demo handlers: A.forgetStable

### US-TESTS-05 A changed setup is untested again
As a modder, I want to know that a changed setup has not been tested.
Acceptance:
- After a switch of a mod the Stability tests page shows the card "This version hasn't been tested yet." with "A 20-minute test checks these mods in this order." and the buttons "Not now" and "Run stability test".
Screens: 66-stab-untested (new)
Demo handlers: recCard, sig()

### US-TESTS-06 Run and cancel a benchmark
As a modder, I want to measure the frame rate of this setup and compare it with the last run.
Acceptance:
- "Run benchmark" shows "Running the benchmark route" with the stage ("Loading Goodsprings", "Walking to Primm", "Crossing the Strip", "Back to the start") and the fps.
- "Cancel" stops it with no toast.
- A finished run shows the toast "Benchmark done: <n> fps average" and the tiles "Average", "1 % low", "Frame time" (with "p99 <n> ms") and "Against <date>" with the change in per cent.
- The chart lists the runs and the tags "Average fps", "1 % low, dashed" and "Changes to the setup" when the setup changed.
Screens: 67-bench-running (new), 68-bench-done (new)
Demo handlers: A.benchGo, A.cancelJob

### US-TESTS-07 Take pictures and compare side by side
As a modder, I want to see two versions of the same place next to each other.
Acceptance:
- "Take pictures" on "Side by side" shows "Taking pictures · <n> of <m> places" with a bar and the button "Cancel".
- When it finishes the toast "New pictures of Beautiful · <version>" appears.
- Two pictures show the captions "A" and "B", each with the profile and version (the version menu and the profile menu).
- The mode "Single" shows one picture with the caption "B".
Screens: 69-pics-taking (new), 70-pics-side-by-side (new), 71-pics-single (new)
Demo handlers: PAGES.pics, A.picsGo, A.picMode

### US-TESTS-08 Pick a place, search, and choose the world
As a modder, I want to find a place quickly and compare the New Vegas and Capital Wasteland maps.
Acceptance:
- "Search places" filters the places by name or world; the place menu shows the matches.
- Choosing a place shows it in both pictures.
- With TTW installed, the world choice reads "New Vegas" and "Capital Wasteland"; without TTW the page shows "New Vegas" in bold text only.
Screens: 72-pics-search (new), 73-pics-world (new)
Demo handlers: picPlaces, A.picPlace, A.picMenu, A.picWorld

### US-TESTS-09 Zoom and reset a picture
As a modder, I want to zoom into a picture and go back to the whole view.
Acceptance:
- A mouse wheel step over a picture zooms by 1.25 (the zoom chips "1x", "2x", "4x", "8x" show the chosen level).
- A double-click on a picture resets the zoom to 1x and centres the pan.
- A chip sets the zoom directly.
Screens: 74-pics-zoomed (new)
Demo handlers: wheel listener, dblclick listener, A.zoom

### US-TESTS-10 Read and filter the log
As a modder, I want to read what the last runs wrote and filter it.
Acceptance:
- The section "Log" shows the warnings and errors of the last runs as tags ("<n> warnings", "<n> errors" or "Clean").
- "Full log · <n> lines" opens the full log with the filter "All", "Warnings", "Errors" and the search "Search the log".
- A search with no hit shows "Nothing matches.".
Screens: 75-log-full (new), 76-log-errors (new)
Demo handlers: testLog, A.logF, IN.logQ

### US-TESTS-13 Home banner runs the test on Stability tests
As a player on Home with an untested setup, I want the banner to start the test where I can follow it.
Acceptance:
- "Run stability test" on the Home banner opens the "Stability tests" page and starts the run.
- The banner reads "Stability test running · <n> %" while it runs, with "Show test" in place of the run button.
Screens: 77-home-banner-run (new)
Demo handlers: recCard, A.stabGo

### US-TESTS-14 Create a profile with a name in use
As a player, I want a new profile with its own name, and told when a name is taken.
Acceptance:
- The Profile menu's "New profile…" opens "New profile" with the field "Name" and "Create".
- A name already used (any case) shows "A profile with that name exists." and does not create.
- A new name creates the profile and makes it active; its mods are all disabled and no toast is shown.
Screens: 78-profile-name-taken (new), 79-profile-created (new)
Demo handlers: A.profNew, nameOk

### US-TESTS-15 Duplicate a profile
As a player, I want to copy a profile to try a change without touching the first.
Acceptance:
- "Duplicate “<name>”…" opens the dialog with the text "Copies mods, groups, load order, LOD and known stable versions. Test history starts fresh."
- "Duplicate" creates the copy and makes it active; its version summary reads "Copied from <name>".
- The copy's Benchmarks and Stability tests pages are empty.
Screens: 80-profile-duplicate (new)
Demo handlers: A.profDup, nameOk

### US-TESTS-16 Rename a profile
As a player, I want to rename a profile.
Acceptance:
- "Rename “<name>”…" opens "Rename profile" with the current name and the button "Rename".
- The top bar shows the new name; no toast is shown.
Screens: 81-profile-rename (new)
Demo handlers: A.profRename, nameOk

### US-TESTS-19 Installed mods are shared between profiles
As a player with several profiles, I want the mod library shared and the enabled set per profile.
Acceptance:
- Every profile lists the same installed mods (the library, 344 entries in the demo).
- Enabling or disabling a mod changes only the active profile.
Screens: 82-profiles-shared (new)
Demo handlers: libraryCopy, modToggle
