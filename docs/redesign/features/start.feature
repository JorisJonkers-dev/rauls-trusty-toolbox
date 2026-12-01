# SPDX-License-Identifier: GPL-3.0-only
# Start area: setup wizard, Home, Play, top bar, Start setup again. Exact UI text from the clickable demo.

Feature: Start: setup wizard, Home and Play

  Background:
    Given the demo is open with its state cleared

  # @wip gap: the Welcome page shows no step bar. The app's step bar is on screen from the Game step on ("Setup steps, step n of 8: Game"),
  # so the step names of the bar are not text on the Welcome page.
  @US-START-01 @wip
  Scenario: First launch shows the welcome step
    Given setup has not been finished
    Then the header shows "Setup"
    And the page shows "Let's get New Vegas ready."
    And the step bar lists "Welcome", "Game", "Storage", "Engine", "TTW", "Profile", "LOD", "Done"
    And the only action is "Start"

  @US-START-02
  Scenario: Game folder is found automatically
    Given I press "Start"
    Then the Game row shows "Looking…" while searching
    And then the Game row shows "Found"
    And the page shows "Version 1.4.0.525 · all DLC found"
    And the "Next" button is enabled

  @US-START-02
  Scenario: Game folder is not found and a wrong folder is rejected
    Given the test situation "Game folder missing" is on
    When I press "Start"
    Then the banner reads "Fallout: New Vegas was not found"
    And the banner text reads "Pick the folder that holds FalloutNV.exe, usually in your Steam or GOG library."
    And the "Next" button is disabled
    When I press "Browse…" and pick "Downloads"
    And I press "Use this folder"
    Then the banner reads "That folder has no FalloutNV.exe"
    And the "Next" button is disabled
    When I press "Browse…" and pick "Steam library"
    And I press "Use this folder"
    Then the Game row shows "Found"

  @US-START-02
  Scenario: Cancel and Escape close the folder picker without a change
    Given I am on the Game step with the game not found
    When I press "Browse…"
    And I press "Cancel"
    Then the dialog "Pick the game folder" is closed
    When I press "Browse…"
    And I press Escape
    Then the dialog "Pick the game folder" is closed

  @US-START-03
  Scenario: Default storage folder has enough space
    Given I am on the Storage step
    Then the Storage row shows the storage folder and the free space
    And the page shows "Mods live here, never in the game folder."
    And no "Low on space" banner is shown

  @US-START-03
  Scenario: Low storage warns but does not block
    Given I am on the Storage step
    When I press "Browse…" and pick "USB stick"
    And I press "Use this folder"
    Then the banner reads "Low on space"
    And the banner text reads "You can go on; TTW and a High LOD may not fit."
    And the "Next" button is enabled

  # @wip gap (spec conflict, owner decision): this scenario and the next say the engine is downloaded (182 MB, a
  # progress card, "Download failed"). The app's Engine step makes the Instance on the engine built into raul and
  # downloads nothing: its card reads "Runs the game · script extenders built in · no download" and a failure reads
  # "Install failed". Demo: docs/design/demo/src/wizard.js (the Engine step).
  @US-START-04 @wip
  Scenario: Engine installs with progress
    Given I am on the Engine step
    Then the Engine row reads "Not installed"
    When I press "Install engine"
    Then the progress card shows "Downloading"
    And "Next" is disabled
    When the install finishes
    Then the Engine row reads "Installed"
    And the "Next" button is enabled

  # @wip gap: see "Engine installs with progress" above (no download in the app, so no 40 % and no "Download failed").
  @US-START-04 @wip
  Scenario: Engine download fails and can be retried
    Given the test situation "Downloads fail" is on
    And I am on the Engine step
    When I press "Install engine"
    And the download reaches 40 %
    Then the Engine row reads "Download failed"
    And the banner reads "The download stopped"
    And the button "Try again" is shown
    When I turn "Downloads fail" off and press "Try again"
    Then the Engine row reads "Installed"

  # @wip gap (page name): the app calls the page "Mods" (its banner and text say "from Mods", "in Mods now"); the
  # demo and this feature say "Installed" (docs/design/demo/src/wizard.js, pages.js NAV). The rename is not made yet.
  @US-START-05 @wip
  Scenario: Install Tale of Two Wastelands during setup
    Given I am on the TTW step with Fallout 3 found and the TTW installer file found
    Then the heading reads "Tale of Two Wastelands" with the tag "Optional"
    And the text reads "Plays Fallout 3 inside New Vegas. You can install it later from Installed."
    And "Next" is disabled
    When I press "Install TTW"
    Then the progress card shows "Checking the Fallout 3 files"
    When the install finishes
    Then the banner reads "TTW 3.4 installed"
    And the banner text reads "It shows in Installed, pinned at the top."
    And the "Next" button is enabled

  # @wip gap (page name): the banner text says "Installed shows TTW as ..." in the demo; the app says "Home keeps
  # TTW as an optional row" (see "Install Tale of Two Wastelands during setup").
  @US-START-05 @wip
  Scenario: Skip TTW and undo the skip
    Given I am on the TTW step with Fallout 3 found
    When I press "Skip for now"
    Then the banner reads "Skipped"
    And the banner text reads "Installed shows TTW as Not installed, with an Add button."
    When I press "Install TTW instead"
    Then the "Skip for now" button is shown again

  @US-START-05
  Scenario: Install TTW is disabled until Fallout 3 is found
    Given the test situation "Fallout 3 not found" is on
    And I am on the TTW step
    Then the Fallout 3 row reads "Not found"
    And the "Install TTW" button is disabled

  # @wip: not an app gap. Needs the Engine and TTW steps (steps/start_jobs.rs, which reach this step through a
  # scripted engine install) and the Find button's "Watching Downloads" state, which the TTW page owns. The picker's
  # TTW rows (the .mpi files in Downloads) are built.
  @US-START-05 @wip
  Scenario: The TTW installer file is found in Downloads or watched for
    Given I am on the TTW step
    Then the "TTW installer file" row shows the installer file found in Downloads and "Found"
    Given the test situation "TTW file not in Downloads" is on
    And I am on the TTW step
    Then the "TTW installer file" row reads "Not found" with the buttons "Browse…" and "Find"
    And "Install TTW" is disabled
    When I press "Find"
    Then the row reads "Watching Downloads" and "Waiting for the file"
    And when the file arrives the toast reads "TTW_3.4.0.mpi arrived in your Downloads"
    And the row reads "Found" and "Install TTW" is enabled

  @US-START-05
  Scenario: Low storage keeps TTW out of setup
    Given the storage folder has less than 25 GB free
    And I am on the TTW step with Fallout 3 found
    Then the banner reads "Not enough space for TTW"
    And the banner text says it "requires 25 GB" and names the free space
    And "Install TTW" is disabled
    And "Skip for now" is shown

  # @wip gap: the app's starting profiles are Beautiful and Empty (`Starting::ALL` in raul-ui-model). Vanilla+, Hardcore and
  # the "Import a collection" card are not offered. The profile cards step is also not written yet.
  @US-START-06 @wip
  Scenario: Starting profile cards with Beautiful selected by default
    Given I am on the Profile step
    Then the profile cards are "Vanilla+", "Beautiful", "Hardcore", "Empty" and "Import a collection"
    And the text reads "A profile is a whole setup: mods, load order, settings and LOD. Switch any time from the top bar."
    And "Beautiful" has aria-checked "true"
    And "Hardcore" shows "uses TTW"
    And "Beautiful" shows "requires TTW"
    And "Import a collection" shows "From a file"

  # @wip gap: the app has no Mod Organizer 2 import offer on the Profile step (no such text in raul-gui's source).
  @US-START-06 @wip
  Scenario: Coming from Mod Organizer 2 is offered on the profile step
    Given I am on the Profile step
    Then the banner reads "Coming from Mod Organizer 2?"
    And the banner text reads "Import one of its profiles. MO2 is only read."
    And the button "Import a profile…" is shown

  # @wip gap: the Hardcore profile is not offered by the app's setup (its starting profiles are Beautiful and Empty:
  # `Starting::ALL` in raul-ui-model). The demo offers Vanilla+, Beautiful, Hardcore, Empty and an import.
  @US-START-07 @wip
  Scenario: Build the first LOD now
    Given I am on the LOD step with profile "Hardcore"
    Then the quality segment shows "Performance" selected
    When I press "Build now"
    Then the progress card shows "Reading your mods"
    When the build finishes
    Then the status reads "Built"

  @US-START-07
  Scenario: Leave the LOD for later and undo
    Given I am on the LOD step
    When I press "Later"
    Then the status reads "Later · shows as Not built"
    And the "Build now instead" button is shown
    And "Next" is enabled

  @US-START-08
  Scenario: Finish setup into Home
    Given I am on the Done step
    Then the page shows "You're set."
    And the summary rows include "Profile" and "LOD"
    When I press "Go to Home"
    Then the Home page is shown
    And no toast is shown

  # @wip spec conflict (owner decision): the Given puts the wizard on the Game step (step 1 of 8), and the Then expects
  # "step 2 of 8" after a reload. The app keeps step 1. The feature or the Given needs fixing first.
  @US-START-09 @wip
  Scenario: Reload keeps the wizard step
    Given I am on the Game step
    When I reload the page
    Then the header shows "Setup · step 2 of 8"

  # @wip gap: the Engine step makes the Instance on the engine built into raul and downloads nothing, so there is no
  # running install to reload (see "Engine installs with progress"). The step that starts it is also not written yet.
  @US-START-09 @wip
  Scenario: Reload during an engine install drops the running job
    Given I am on the Engine step and the install is running
    When I reload the page
    Then the header shows "Setup · step 4 of 8"
    And the Engine row reads "Not installed"

  # @wip gap (test world): the untested banner shows only once the Instance has a mod on, and the synthetic Instance has none, so it never shows. Needs a mod in the world's Instance.
  @US-START-10 @wip
  Scenario: Not now hides the stability banner until the version changes
    Given Home shows "This version hasn't been tested yet."
    When I press "Not now"
    Then the banner is hidden
    When I reload the page
    Then the banner is still hidden

  # @wip gap (test world): the untested banner shows only once the Instance has a mod on, and the synthetic Instance has none, so it never shows. Needs a mod in the world's Instance.
  @US-START-10 @wip
  Scenario: Run stability test from the banner
    Given Home shows the banner with "Run stability test"
    When I press "Run stability test"
    Then the Stability tests page is shown
    When I go to Home
    Then the banner reads "Stability test running · NN %" with "Show test"
    When the test passes
    Then the toast reads "Stability test passed. This setup is now Tested stable"
    And the banner is hidden

  # @wip gap (test world): the untested banner shows only once the Instance has a mod on, and the synthetic Instance has none, so it never shows. Needs a mod in the world's Instance.
  @US-START-10 @wip
  Scenario: Revert to last stable version asks first
    Given Home shows the banner with "Revert to last stable version"
    When I press "Revert to last stable version"
    Then the dialog starts with "Revert to"
    And the dialog has buttons "Cancel" and "Revert"

  # @wip: the Given uses the Hardcore profile, which the app does not offer as a starting profile (see the gap above the
  # Build first LOD scenario). The "Checks rows are" step is not written yet (follow-up).
  @US-START-11 @wip
  Scenario: Setup rows open their pages
    Given Home is shown for profile "Hardcore"
    Then the Checks rows are "Fallout: New Vegas", "Tale of Two Wastelands", "Mods", "Load order" and "LOD"
    When I press the row "Tale of Two Wastelands"
    Then the Installed page is shown
    When I press the row "Load order"
    Then the Load order page is shown
    When I press the row "LOD"
    Then the LOD page is shown

  # @wip: the Given uses the Hardcore profile, which the app does not offer as a starting profile. The status card's
  # "version name with its stable chip" step is not written yet (follow-up).
  @US-START-11 @wip
  Scenario: Home shows the version, last played and playtime
    Given Home is shown for profile "Hardcore"
    Then the status card shows the version name with its stable chip
    And "Last played" reads "Not yet"
    And "Playtime" reads "0 h"

  # @wip: steps not written. The Given (skip TTW, profile Empty, LOD left for later, then Go to Home) is a composite step
  # of the wizard that is not written yet (follow-up).
  @US-START-12 @wip
  Scenario: Home after skipping TTW and LOD
    Given I skipped TTW, chose profile "Empty" and left LOD for later
    When I press "Go to Home"
    Then the status reads "Ready, with warnings"
    And the Checks row "Tale of Two Wastelands" reads "Not installed"
    And the Checks row "LOD" reads "Not built"
    And Last played reads "Not yet"

  # @wip gap (test world): the checks finish before the first frame can show "Checking"; the doctor check has no hold for a test, so its Checking states are not observable yet.
  @US-START-13 @wip
  Scenario: Play checks eight things and waits on warnings
    Given Home is shown for profile "Hardcore"
    When I press "Play"
    Then the top button reads "Checking n/8" and is disabled
    And the status reads "Checking before play"
    And the page reads "Checking this profile" and "Check n of 8"
    When the checks finish
    Then the card reads "Before you play: N warnings"
    And each warning row has its tag and a fix button
    And the card has the button "Cancel" only
    And the top bar shows "Play anyway"

  # @wip gap (test world): the checks finish before the first frame can show "Checking"; the doctor check has no hold for a test, so its Checking states are not observable yet.
  @US-START-13 @wip
  Scenario: Cancel stops the checks
    Given Play is checking
    When I press "Cancel"
    Then Home is shown normally
    And the page does not show "Checking this profile"

  # @wip gap (spec): the scenario has no Home precondition, so the top bar's Play is not on screen (the wizard is). The situation "Engine files damaged" is not a test situation yet.
  @US-START-14 @wip
  Scenario: A damaged engine stops Play with a repair button
    Given the test situation "Engine files damaged" is on
    When I press "Play"
    Then the card reads "Play stopped: 1 check failed"
    And the row "Engine" shows "3 engine files changed"
    And the card has the buttons "Copy details" and "Repair engine"
    When I press "Repair engine"
    Then the toast reads "Engine repaired"

  # @wip gap (spec): the scenario has no Home precondition, so the top bar's Play is not on screen (the wizard is).
  @US-START-14 @wip
  Scenario: A missing game opens the folder picker from Play
    Given the test situation "Game folder missing" is on
    When I press "Play"
    Then the row "Fallout: New Vegas" shows "Game folder not found"
    When I press "Find the game…"
    Then the dialog "Pick the game folder" is shown

  # @wip gap (test world): Play anyway starts the game, and the synthetic New Vegas copy cannot run; no stand-in game process exists yet.
  @US-START-15 @wip
  Scenario: Play anyway, then Stop records playtime (N is the elapsed time shown in seconds)
    Given Play shows its warnings
    When I press "Play anyway"
    Then the top button reads "Stop · N s"
    And the footer reads "Playing · Hardcore · N s"
    When I press "Stop · N s"
    Then the toast reads "Played N s. Added to your playtime"
    And Last played reads "Today · N s"
    And Playtime reads "N s"

  @US-START-16
  Scenario: Profile menu and switching from the top bar
    Given Home is shown
    When I press the "Profile" chip
    Then the menu has the heading "Profiles"
    And the menu offers "New profile…", "Duplicate “Hardcore”…", "Rename “Hardcore”…" and "Delete “Hardcore”…"
    When I press "Beautiful" in the list of profiles
    Then the top bar shows the profile "Beautiful"
    And no toast is shown

  @US-START-16
  Scenario: Search field opens and closes
    Given Home is shown
    When I press "Search or go to…"
    Then the search dialog is shown
    When I press Escape
    Then the search dialog is closed

  @US-START-16
  Scenario: Ctrl K opens search from Home
    Given Home is shown
    When I press Ctrl K
    Then the search dialog is shown

  @US-START-17
  Scenario: Start setup again needs confirmation
    Given setup is finished
    When I open Settings and expand "Advanced"
    And I press "Start setup again…"
    Then the dialog reads "Start setup again?"
    When I press "Cancel"
    Then the setup is unchanged
    When I press "Start setup again…" and confirm "Start setup again"
    Then the page shows "Let's get New Vegas ready."

  # @wip gap (not written yet): needs the wizard's Mods and LOD steps (Skip for now, the banner texts) and the collection install check, which are still to write.
  @US-START-18 @wip
  Scenario: Finish setup with the collection's mods still to install
    Given I chose the profile "Beautiful" and skipped TTW
    When I go to the Mods step and press "Skip for now"
    And I go to the LOD step
    Then the banner reads "Later: finish the mods first"
    And the banner text reads "LOD is built from your mods. N mods still to install. You can build it from the LOD page."
    And "Next" is enabled
    When I press "Next" and "Go to Home"
    Then the status reads "Ready, with warnings"
    And the Checks row "Mods not complete" reads "N mods missing"
    When I press the row "Mods not complete"
    Then the Collections page is shown with the profile "Beautiful"

  # @wip gap (not written yet): needs the wizard's Mods and LOD steps (Skip for now, the banner texts) and the collection install check, which are still to write.
  @US-START-19 @wip
  Scenario: The Beautiful profile holds the whole collection after a default setup
    Given I finish setup with the profile "Beautiful" and the mods are not left
    Then the profile "Beautiful" has the collection's mods on, except the ones built from your files or by the Toolbox
    And its mods are grouped like the collection with only the first group open
