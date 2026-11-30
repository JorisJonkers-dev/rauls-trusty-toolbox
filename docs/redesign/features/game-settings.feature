# SPDX-License-Identifier: GPL-3.0-only
# Area: game settings (the Game settings page in PLAY: the game's options and INI files; one set for every profile,
# edits stay pending until "Save changes"). Stories: redesign/stories/game-settings.md.
Feature: Game settings

  Background:
    Given Raul's Toolbox setup is finished
    And the profile "Hardcore" is active
    And I am on the "Game settings" page

  @US-GAME-01
  Scenario: Open Game settings and see its options
    Then the header reads "Game settings" and "17 options"
    And the tabs "Options" and "INI files" are shown with "Options" selected
    And the options are grouped in the sections "DISPLAY", "GRAPHICS", "GAMEPLAY", "AUDIO" and "CONTROLS"
    And the sidebar item "Game settings" is in the PLAY group

  @US-GAME-02
  Scenario: Game settings are one set for every profile
    When I choose "Window mode" "Borderless"
    And I save the changes
    And I switch to the profile "Beautiful"
    And I open "Game settings"
    Then "Window mode" reads "Borderless"

  @US-GAME-03
  Scenario: Changes wait in the unsaved settings bar until I save them
    When I choose "Frame rate limit" "144"
    Then the bar at the bottom right reads "Unsaved settings" with "Discard" and "Save changes"
    And the changes bar "You have unsaved changes" is not shown
    When I click "Save changes"
    Then I see the toast "Game settings saved"
    And the bar is gone
    When I choose "Frame rate limit" "60" and then "Discard"
    Then "Frame rate limit" still reads "144"

  @US-GAME-04
  Scenario: Choosing the saved value again clears the bar
    When I choose "V-sync" off
    Then the bar reads "Unsaved settings"
    When I switch "V-sync" on again
    Then the bar is gone

  @US-GAME-05
  Scenario: Display and resolution
    When I open "Display"
    Then I see the choices "Primary display", "DELL U2720Q · 3840×2160" and "LG 27GL850 · 2560×1440"
    When I choose "Primary display" for "Display"
    Then the "Resolution" choices are "1280 × 720", "1920 × 1080" and "2560 × 1440"
    When I choose "DELL U2720Q · 3840×2160" for "Display"
    Then the "Resolution" choices also include "3840 × 2160"

  @US-GAME-06
  Scenario: Borderless window mode uses the display's resolution
    When I choose "Borderless" for "Window mode"
    Then "Resolution" reads "Uses the display’s resolution" and has no choice
    When I choose "Windowed" for "Window mode"
    Then "Resolution" shows its choice again

  @US-GAME-07
  Scenario: A custom frame rate limit
    When I choose "Custom…" for "Frame rate limit"
    Then I see a number field "Frame rate limit in fps" with "fps" after it
    When I type "5" in the field
    Then I see "Use 20 to 500"
    When I type "120" in the field
    Then the bar reads "Unsaved settings"

  @US-GAME-08
  Scenario: The graphics, gameplay, audio and controls rows
    Then "Upscaling" has the help "Smaller render, sharper, more FPS" and the choices "Off" and "FSR"
    And "Look" has the choices "Original" and "Modern"
    And "Shadow distance" is a slider from "Near" to "Very far"
    And "Texture filtering" has the choices "Off", "4x", "8x" and "16x"
    And "Field of view" reads "75°" and "Master volume" reads "80 %"
    And "Mouse sensitivity", "Mouse acceleration", "Vertical = horizontal" and "Invert mouse Y" are shown under "CONTROLS"

  @US-GAME-09
  Scenario: Edit an option in the INI file instead
    When I open the details of "Field of view"
    And I switch "Field of view: edit in the INI file instead" on
    Then the row shows the raw value with the button "Open in INI" and the tag "Edited in INI"
    When I switch "Field of view: edit in the INI file instead" off
    Then the confirm "Go back to the slider?" says "Your INI value (…) will be replaced by 75."
    And the buttons are "Keep INI value" and "Use slider"
    When I press "Use slider"
    Then the row is a slider again and the bar reads "Unsaved settings"

  @US-GAME-10
  Scenario: The INI files tab shows the game's files as lines
    When I open the tab "INI files"
    Then the "Game files" choice lists "Fallout.ini", "FalloutPrefs.ini" and "FalloutCustom.ini"
    And the "Mod files" choice lists the INI files of the enabled mods ("nvtf.ini" and "NVAC.ini" for Hardcore), or says "No enabled mod ships an INI." when none does
    When I choose "FalloutPrefs.ini"
    Then the section "SET IN OPTIONS" lists its lines with the tag "Set in Options" and the button "Open option"
    And the section "OTHER LINES" lists the lines with no option

  @US-GAME-11
  Scenario: Edit a line in the INI file
    Given "Field of view" is edited in the INI
    When I open the tab "INI files" on "FalloutPrefs.ini"
    Then the section "EDITED IN INI" shows "fDefaultFOV=" with an editable field
    When I type "90" in the field
    Then the bar reads "Unsaved settings"
    When I click "Save changes"
    Then "Field of view" reads "90" in the Options tab

  @US-GAME-12
  Scenario: Jump between an option and its INI line
    When I press "Open in INI" on "Field of view"
    Then the INI files tab opens on "FalloutPrefs.ini" with the line "fDefaultFOV" highlighted
    When I press "Open option" on a line set in Options
    Then the Options tab opens with that option's row open

  @US-GAME-13
  Scenario: Mod INI files are read only
    Given "Nevada Skies" is enabled and ships "NMCSky.ini"
    When I open the tab "INI files" and choose "NMCSky.ini"
    Then the section "NMCSky.ini" reads "Read only"
    And a line that an option also sets reads "Overridden by <option>" with the button "Show"

  @US-GAME-14
  Scenario: Match the mouse feel of another shooter
    When I open "Match sensitivity from"
    Then I see the games "CS2", "Valorant", "Apex Legends" and "Overwatch 2"
    And the fields "Sensitivity" and "Mouse DPI"
    When I choose "Valorant" and enter sensitivity "1" and DPI "800"
    Then I see "≈ <n> cm per 360°"
    When I press "Use this"
    Then "Mouse sensitivity" is set, "Mouse acceleration" is off and "Vertical = horizontal" is on
    And I see "Mouse sensitivity set to <value>", "Mouse acceleration turned off" and "Vertical sensitivity matched to horizontal"
    And the bar reads "Unsaved settings"

  @US-GAME-15
  Scenario: Match sensitivity says when the slider cannot reach the value
    When I enter a sensitivity that the slider cannot reach
    Then I see "The slider is as close as it goes"

  @US-GAME-16
  Scenario: Match sensitivity is blocked when the INI sets mouse sensitivity
    Given "Mouse sensitivity" is edited in the INI
    When I open "Match sensitivity from"
    Then I see "Mouse sensitivity is edited in the INI"
    And "Use this" is disabled
