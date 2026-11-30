# SPDX-License-Identifier: GPL-3.0-only
# Area: pages (Load order, LOD and LOD settings, Install Tale of Two Wastelands, System, Doctor, Settings)
# Source stories: redesign/stories/pages.md. Exact UI text in quotes. Game settings are in game-settings.feature,
# Versions and profiles in versions.feature.
# Background is the demo state after first-run setup: profile "Hardcore" (7 of 344 mods enabled, TTW installed).

Feature: Load order
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"
    And I am on the "Load order" page

  @US-PAGES-01
  Scenario: See the load order status and what needs fixing
    Then the header status reads "24 plugins · 24 enabled · 4 out of order · untested change"
    And the "Load order" sidebar badge is 5 with the title "4 out of order, untested change"
    And the sections "BASE GAME" and "YOUR PLUGINS" are shown
    And the plugin "WMX-DLCMerged.esp" is tagged "Out of order"

  @US-PAGES-02
  Scenario: Search plugins
    When I type "wmx" into "Search plugins"
    Then only plugins matching "wmx" by file or mod name are listed
    When I type "zzz" into "Search plugins"
    Then I see "No plugins match."
    When I clear "Search plugins"
    Then every plugin is listed again

  @US-PAGES-03
  Scenario: Show only out-of-order plugins
    When I choose the filter "Out of order 4"
    Then only the 4 out-of-order plugins are listed
    And the filter "All 7" is available again when I choose it

  @US-PAGES-04
  Scenario: Turn a plugin off and undo it from the page header
    When I click the checkbox "Tougher Traders.esp enabled"
    Then the checkbox reads "Tougher Traders.esp disabled"
    And no toast is shown
    When I click "Undo" in the action bar
    Then "Tougher Traders.esp" is active again

  @US-PAGES-05
  Scenario: Preview a sort and cancel it
    When I click "Sort…"
    Then the action bar shows "Cancel" and "Apply 4 moves"
    And the card "The 4 moves" lists each moved plugin with "Up N" or "Down N"
    And I see "A restore point is made first, and Undo stays after."
    When I click "Cancel"
    Then the preview is gone and no toast is shown

  @US-PAGES-06
  Scenario: Apply a sort
    Given I have previewed the sort
    When I click "Apply 4 moves"
    Then the header status reads "24 plugins · 24 enabled · sorted · untested change"
    And the "Load order" sidebar badge is 1 with the title "untested change"
    And the changes bar "You have unsaved changes" is shown with "View changes"

  @US-PAGES-07
  Scenario: Move a plugin with Alt+Down
    When I focus the plugin "JSawyer Ultimate.esm"
    And I press "Alt+ArrowDown"
    Then "JSawyer Ultimate.esm" has moved one place down

  @US-PAGES-08
  Scenario: Switch profile from the top bar
    When I click the "Profile Hardcore" button in the top bar
    Then the menu "Profiles" lists the profiles, and a profile whose setup is not tested is marked "not tested"
    And the menu offers "New profile…", "Duplicate “Hardcore”…", "Rename “Hardcore”…" and "Delete “Hardcore”…"
    When I choose "Beautiful"
    Then no toast is shown
    And the top bar reads "Profile Beautiful"
    And the page is still "Load order"
    When I open the profile menu and press "Escape"
    Then the menu closes and the profile is still "Beautiful"

Feature: LOD
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"
    And I am on the "LOD" page

  @US-PAGES-09
  Scenario: See whether LOD is built and current
    Then the status reads "Up to date" with "Matches your 7 enabled mods."
    And the status shows "Built 2 days ago" with "1.1 GB" and "Performance"
    And there is no LOD sidebar badge
    When I switch to a profile with no LOD built and open LOD
    Then the status reads "Not built" with "Far away looks flat until you build it."
    And the button "Build LOD" is shown
    And the LOD sidebar badge is shown

  @US-PAGES-10
  Scenario: Build LOD with progress
    Given the profile has no LOD
    When I click "Build LOD"
    Then the status shows "Building · NN %" and "Reading your mods", "Terrain", "Objects", "Trees" or "Packing" with "step N of 5"
    And the action bar shows "Cancel…"
    When the build finishes
    Then a toast reads "LOD for <profile> is ready"
    And the status reads "Up to date"

  @US-PAGES-11
  Scenario: Stop a LOD build after confirming
    Given a LOD build is running
    When I click "Cancel…"
    Then a dialog titled "Stop the LOD build?" shows "The LOD you had stays in place."
    When I click "Cancel" in the dialog
    Then the build is still running
    When I click "Cancel…" and then "Stop build"
    Then the build stops with no toast and the LOD you had stays in place

  @US-PAGES-12
  Scenario: LOD goes out of date after a quality or mod change
    Given LOD is up to date
    When I choose the quality "High"
    Then the status reads "Out of date" with "Quality changed since the last build."
    And the LOD sidebar badge reads "LOD out of date"
    When I change a mod that is enabled
    And I open LOD
    Then the status reads "Out of date" with "Mods changed since the last build."

  @US-PAGES-13
  Scenario: Choose a quality preset
    When I choose the quality "Performance"
    Then the help text reads "Smaller textures, nearer distance, sparse trees."
    When I choose the quality "Balanced"
    Then the help text reads "Matches the game’s own LOD."
    When I choose the quality "High"
    Then the help text reads "Sharper textures, farther, denser trees."

  @US-PAGES-14
  Scenario: Fine-tune each control and reset
    When I click "Fine-tune"
    Then the page "LOD settings" is shown with "Texture size", "Distance", "Tree density" and "Far desert plants"
    When I choose texture size "1024" and tree density "Sparse"
    And I set "Distance" to 4
    Then the distance label reads "Far"
    And LOD shows "Custom" when I return with "Done"
    When I click "Restore defaults"
    Then the dialog "Restore the default LOD settings?" lists the values that change
    When I click "Restore defaults" in the dialog
    Then the values go back to the quality's own values

  @US-PAGES-15
  Scenario: Open LOD details
    When I click the "Details" header
    Then I see "Profile", "Built", "Size", "Worlds" and "Mods in it"
    And "Worlds" reads "Mojave Wasteland and the DLC worlds"

  @US-PAGES-35
  Scenario: LOD is managed from Installed
    Given the LOD is built
    When I click "Manage in Installed"
    Then the Installed page is shown with the generated LOD row open
    And the "GENERATED LOD" group is open

Feature: LOD settings
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"
    And I am on the "LOD settings" page

  @US-PAGES-33
  Scenario: Advanced LOD settings behind a warning
    When I unfold "ADVANCED SETTINGS"
    Then I see the warning "These settings change how distant land is built."
    And I see "Wrong values can leave distant land missing, slow or broken in the game."
    And the advanced settings are locked
    When I tick "I understand that wrong values can leave distant land missing, slow or broken."
    Then the advanced settings can be changed
    When I click "Restore defaults" and confirm "Restore defaults"
    Then "Undo restore" brings the changed settings back

Feature: Install Tale of Two Wastelands
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore" and Tale of Two Wastelands is not installed
    And I am on the "Installed" page

  @US-PAGES-16
  Scenario: Start TTW from Installed and see Fallout 3 found
    Then the TTW group shows "Tale of Two Wastelands" with "Not installed" and "Install…"
    When I click "Install…"
    Then the page "Install Tale of Two Wastelands" shows "Step 1 of 4"
    And the step "Fallout 3" reads "Found"
    And "Next: TTW file" is enabled

  @US-PAGES-17
  Scenario: Fallout 3 not found, then Find and Browse
    Given Fallout 3 is not found
    When I click "Install…"
    Then "Fallout 3" reads "Not found" with "No Fallout 3 folder found"
    And "Next: TTW file" is disabled
    When I click "Find"
    Then a toast reads "Fallout 3 not found. Try Browse"
    When I click "Browse…" and choose a folder that is not Fallout 3 and click "Use this folder"
    Then a toast reads "No Fallout 3 in that folder"
    When I click "Browse…" and choose the Steam library and click "Use this folder"
    Then "Fallout 3" reads "Found"
    And "Next: TTW file" is enabled

  @US-PAGES-18
  Scenario: TTW installer file and download page
    Given I am on step "TTW file"
    Then I see "TTW installer file" with the file name and its folder
    When I click "Get the file"
    Then a toast reads "The TTW download page opened in your browser"
    When I click "Browse…"
    Then a toast reads "Your file browser opened"
    When I click "Back"
    Then the page shows "Step 1 of 4"

  @US-PAGES-19
  Scenario: Install is blocked on low disk space
    Given I am on step "Install" and free space is under 20 GB
    Then I see "25 GB, only N GB free"
    And I see "Not enough space"
    And "Install" is disabled
    And the buttons "Free up space…" and "Change storage" are shown

  @US-PAGES-20
  Scenario: Install TTW with progress, cancel and finish
    Given I am on step "Install"
    When I click "Install"
    Then the progress card shows a stage and "NN % · about N min left"
    When I click "Cancel"
    Then the install stops with no toast and I am on step "Install" again
    When I click "Install" and wait for it to finish
    Then the banner reads "Tale of Two Wastelands 3.4 is in your mods"
    And a toast reads "Tale of Two Wastelands installed"
    When I click "Done"
    Then I am on the "Installed" page

Feature: System
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"
    And automatic update checks are on

  @US-PAGES-21
  Scenario: Check for updates when System opens
    When I open "System"
    Then the header reads "Checking for updates…" with an indeterminate bar
    When the check finishes
    Then the header reads "Update available" followed by "Checked just now"
    And the "System" sidebar badge shows an up arrow

  @US-PAGES-22
  Scenario: See what an update changes, per part
    Given an update is available
    Then the banner reads "Update available" and "Raul's Toolbox 0.6.0 and engine 0.25.0 are ready"
    And the group "TOOLBOX AND ENGINE" has the row "Raul's Toolbox" with "This app" and "0.5.0 → 0.6.0"
    And the row "Engine" has "Runs the game" and "0.24.0 → 0.25.0"
    When I click the row "Raul's Toolbox"
    Then I see the version "0.6.0" with the tag "With the update" and the tag "Feature"

  @US-PAGES-23
  Scenario: Update Raul's Toolbox with progress
    Given an update is available
    When I click "Update to 0.6.0"
    Then the banner reads "Updating to 0.6.0 · NN %" with a stage
    And the action bar shows "Cancel"
    When the update finishes
    Then a toast reads "Updated to Raul's Toolbox 0.6.0"
    And the banner reads "Updated to 0.6.0"

  @US-PAGES-24
  Scenario: Update fails, then retry works
    Given the download fails
    When I click "Update to 0.6.0"
    Then the alert reads "The download stopped" with "The server didn't answer. Your current version is untouched."
    And the action bar shows "Try again"
    When the download works and I click "Try again"
    Then the banner reads "Updated to 0.6.0"

  @US-PAGES-25
  Scenario: Use or remove an engine build, with confirm
    When I open "Engine builds"
    And I click "Use this build…" for "Engine 0.23.0"
    Then the dialog "Use engine 0.23.0?" reads "The game runs on 0.23.0 from the next start. You can switch back here."
    When I click "Use 0.23.0"
    Then the engine in use is 0.23.0 and no toast is shown
    When I click "Remove…" for "Engine 0.24.0"
    Then the dialog "Remove engine 0.24.0?" reads "You can’t switch back to it after this."
    When I click "Remove"
    Then "Engine 0.24.0" is no longer listed

  @US-PAGES-26
  Scenario: Update the LOOT sorting rules
    When I click "Update LOOT rules"
    Then the header reads "Updating…" and a progress bar is shown
    When the update finishes
    Then a toast reads "LOOT rules updated: 4 new messages"

  @US-PAGES-34
  Scenario: Update the engine on its own
    Given a newer engine exists
    When I open System
    Then the Engine row has the button "Update to 0.25.0"
    When I click "Update to 0.25.0"
    Then I see the stages and the banner "The game keeps running on 0.24.0 until the next start."
    And the toast "Engine 0.25.0 will run the game from the next start. 0.24.0 is kept"
    And the Toolbox version is unchanged
    When I click "Go back to 0.24.0…" and confirm "Go back"
    Then the engine in use is 0.24.0

Feature: Doctor
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"

  @US-PAGES-27
  Scenario: Run the checks and read the results
    Given I am on "Doctor" and nothing has run
    Then the header reads "Not run yet" and the button is "Run all checks"
    When I click "Run all checks"
    Then the header reads "Checking N of 12" and the button is "Cancel"
    When the checks finish
    Then the header shows "2 warnings" and "Ran just now · Hardcore"
    And the button reads "Run all checks again"
    When I click the group "GAME AND STORAGE"
    Then its rows are hidden

  @US-PAGES-28
  Scenario: Repair a damaged engine from Doctor
    Given the engine files are damaged
    When I run all checks on Doctor
    Then the row "Engine" reads "Damaged" with "Repair engine"
    When I click "Repair engine"
    Then a toast reads "Engine repaired"
    And "Engine" reads "0.24.0 · OK"

Feature: Settings
  Background:
    Given Raul's Toolbox is set up with the profile "Hardcore"
    And I am on the "Settings" page

  @US-PAGES-30
  Scenario: Storage folder and download cache
    Then "Storage folder" shows "Mods, LOD and backups live here" with the free space in GB
    When I click "Clean up…" under "Download cache"
    Then the dialog "Clean up the download cache?" offers "Clean up"
    When I click "Clean up"
    Then the cache is empty and no toast is shown

  @US-PAGES-31
  Scenario: Appearance switches apply at once
    When I open the section "APPEARANCE"
    And I switch on "Reduce motion"
    And I switch on "High contrast"
    And I switch on "Larger text"
    Then each switch is on

  @US-PAGES-32
  Scenario: Updates setting, TTW row and start setup again
    When I open the section "UPDATES"
    Then "Check for updates when System opens" says "At most once every 5 minutes."
    And the "Tale of Two Wastelands" row reads "Installed" with "Show in Installed"
    When I click "Start setup again…"
    Then the dialog "Start setup again?" is shown
    When I click "Cancel"
    Then nothing is reset
