# SPDX-License-Identifier: GPL-3.0-only
# Area: versions (the Versions page, the changes bar and View changes, Create new version, revert, deleting versions and
# profiles, version sizes, LOD built once and reused). Stories: redesign/stories/versions.md.
# A version is made only when the player saves; a change only marks the profile as changed.
Feature: Versions of a profile

  Background:
    Given Raul's Toolbox setup is finished
    And the profile "Beautiful" is active with the versions "First version" and "Wasteland Flora Overhaul enabled" (current)

  @US-VERS-01
  Scenario: A change is not a version until I save it
    When I switch "NMC's Texture Pack" on in Installed
    Then no version is added
    And the changes bar reads "You have unsaved changes" with "View changes"
    When I click "View changes" and then "Create new version…"
    And I type "With NMC" in "Name" and click "Create"
    Then the Versions page lists "With NMC" as "Current"
    And the changes bar is gone

  @US-VERS-02
  Scenario: View changes lists what changed in sections
    Given I have switched "NMC's Texture Pack" on and "Tougher Traders" off
    When I click "View changes"
    Then the dialog "Changes to Beautiful" lists the sections "Enabled or disabled (2)" and "Load order (1)", only for what changed
    And each line reads the name and the old value "→" the new value
    When I click the section "Enabled or disabled (2)"
    Then its lines are hidden
    And the buttons "Discard all", "Create new version…" and "Save to Wasteland Flora Overhaul enabled" are shown

  @US-VERS-03
  Scenario: Undo one change in the dialog, then discard the rest
    Given I have switched "NMC's Texture Pack" on and "Tougher Traders" off
    When I open "View changes" and press the undo icon of "Tougher Traders"
    Then "Tougher Traders" is enabled again and the dialog still lists "NMC's Texture Pack"
    When I press "Discard all"
    Then "NMC's Texture Pack" is off again
    And the changes bar is gone and no version is added

  @US-VERS-04
  Scenario: Save the changes into the current version
    Given I have switched a mod on
    When I open "View changes" and press "Save to Wasteland Flora Overhaul enabled"
    Then the number of versions stays the same
    And the current version keeps its name and its summary is updated
    And the changes bar is gone

  @US-VERS-05
  Scenario: Create a new version with a name
    Given I have switched a mod on
    When I open "View changes" and press "Create new version…"
    Then the dialog "Create new version" reads "The current mods, order and game settings are kept under this name. Wasteland Flora Overhaul enabled stays as it was."
    And "Create" is disabled while the name is empty
    When I type "Wasteland Flora Overhaul enabled" in "Name" and click "Create"
    Then I see "A version with that name exists."
    When I type "Without flora" and click "Create"
    Then "Without flora" is the current version and the changes bar is gone
    When I press "Back"
    Then I return to the list of changes

  @US-VERS-06
  Scenario: Read the Versions page
    When I open the "Versions" page
    Then the header reads "Versions of Beautiful", "2 versions · <size>" and the chip "Tested stable" or "Not tested yet"
    And I see "Saved points of this profile. Go back to any of them."
    And the versions are listed newest first, each with its date, its summary and its size
    And the current version has the tag "Current"
    And a version shows its status "Stable", "Crashed" or "Not tested"
    When I click a version row
    Then I see "Mods" with "<n> of <m> enabled", "Plugins", "Stability" and "Benchmark"

  @US-VERS-07
  Scenario: Revert to an older version
    Given I am on the "Versions" page
    When I click "Revert…" on "First version"
    Then the dialog "Revert to First version?" reads "Mods, order and game settings become “Started with 9 mods enabled” again. Other versions stay in the list."
    When I press Escape
    Then no version changes
    When I click "Revert…" and then "Revert"
    Then "First version" is the current version
    And every version is still listed

  @US-VERS-08
  Scenario: Go back to a later version
    Given "First version" is the current version
    When I click "Use this version…" on "Wasteland Flora Overhaul enabled"
    Then the dialog "Go to Wasteland Flora Overhaul enabled?" has the button "Use this version"
    When I click "Use this version"
    Then "Wasteland Flora Overhaul enabled" is the current version

  @US-VERS-09
  Scenario: Revert to the last stable version from the banner
    Given the setup is untested and an older version passed
    When I click "Revert to last stable version" on the untested card
    Then I see the dialog "Revert to" with the version's name
    When I press Escape
    Then no version changes

  @US-VERS-10
  Scenario: Deleting a version says what goes and what stays
    Given "First version" is not the current version
    When I click "Delete version…" on "First version"
    Then the dialog "Delete “First version”?" shows "Frees <size>"
    And it lists "This version" as "Deleted"
    And each LOD build only this version uses as "Deleted", and each LOD build another version uses as "Kept, used by <profile · version>"
    And the picture sets, benchmarks and stability tests of the version are "Deleted"
    When I click "Delete version"
    Then "First version" is no longer listed
    And the current version is unchanged

  @US-VERS-11
  Scenario: The current version cannot be deleted or reverted to
    Given I am on the "Versions" page
    Then the current version has no "Revert…" and no "Delete version…" button

  @US-VERS-12
  Scenario: Deleting a profile says what goes and what stays
    Given more than one profile exists
    When I open the Profile menu and click "Delete “Beautiful”…"
    Then the dialog "Delete “Beautiful”?" shows "Frees <size>"
    And it lists the versions, the LOD builds, the picture sets and the benchmarks and stability tests as "Deleted" or "Kept, used by …"
    And I see "Installed mods stay. Other profiles can use them."
    When I click "Delete profile"
    Then "Beautiful" is gone from the Profile menu
    And the first remaining profile is the active one

  @US-VERS-13
  Scenario: Delete is disabled for the only profile
    Given only one profile exists
    When I open the Profile menu
    Then "Delete “<name>”…" is disabled

  @US-VERS-14
  Scenario: Version sizes add up the LOD once
    Given the LOD of "Beautiful" is also used by a version of "Hardcore"
    When I open the "Versions" page
    Then the header size counts the shared LOD once
    And hovering a version's size shows "Shared: its LOD is also used by <profile · version>. Shared data counts once in the total."
    And a version with its own files shows "Its own files"

  @US-VERS-15
  Scenario: A LOD build that matches another one is reused
    Given the LOD of "Beautiful" has been built with the same mods and quality as "Hardcore" now has
    Then the LOD of "Hardcore" is reused and no build runs
    And the LOD page reads "Up to date" with "Reused from Beautiful · <version>. No rebuild needed."
    And the generated LOD row in Installed reads "Up to date · reused from Beautiful · <version>"

  @US-VERS-16
  Scenario: The changes bar shows on the pages where changes can be made
    Given a change has been made and not saved
    Then the changes bar "You have unsaved changes" is shown on Home, Installed, Collections, Versions, Benchmarks, Stability tests, Side by side, Load order, LOD, Settings and Game settings
    But the changes bar is not shown on System or Doctor
    And while game settings are being edited the bar reads "Unsaved settings" instead (see game-settings.feature)
