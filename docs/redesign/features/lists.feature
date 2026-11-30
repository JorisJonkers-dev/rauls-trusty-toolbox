# Area: lists (Mod lists, the Nexus key, import and export, the extras)
# Source stories: redesign/stories/lists.md. Exact UI text in quotes.
# Background is the demo state after setup: TTW added, a profile "Mine" with its mods off.
# The Nexus check says "Premium" unless a test situation (Ctrl+Shift+D) says otherwise.

Feature: Mod lists
  Background:
    Given Raul's Toolbox is set up with the profile "Mine" and TTW added and on
    And I am on "Mods" with the tab "Mod lists"

  @US-LISTS-01
  Scenario: Choose a Mod list
    Then I see "Bundled with the Toolbox" with "Beautiful", "332 mods" and a size
    And "My lists" says "No lists of your own yet."
    When I press Tab until "Beautiful" is focused and press Enter
    Then the plan of "Beautiful" is open and "Back" is focused
    When I press Enter
    Then the lists are shown and "Beautiful" is focused

  @US-LISTS-02
  Scenario: See what a list has and what it lacks
    When I open "Beautiful"
    Then the tiles read "Present 11", "Ready to install 28", "To download 291" and "Switched off 2"
    And each row shows its number, its name and where to get it
    When I click the number of a row
    Then its file name, size and place in the list are shown

  @US-LISTS-03
  Scenario: Find a mod in a long list
    When I open "Beautiful"
    And I search for "a"
    Then at most 120 rows are shown and "Show … more" is offered
    When I choose the filter "Off"
    Then 2 rows are shown with "Replaced by the LOD the Toolbox builds"

  @US-LISTS-04
  Scenario: A list that needs Tale of Two Wastelands
    Given TTW is not added
    When I open "Beautiful"
    Then "Beautiful needs Tale of Two Wastelands" offers "Add TTW…" and "Install" is off

  @US-LISTS-05
  Scenario: Know what an install changes
    When I open "Beautiful" and click "Install 28 mods…"
    Then the dialog "Install 28 mods into Mine?" says "Nothing is removed" and "28 mods, in list order"
    When I press Escape
    Then nothing changed

  @US-LISTS-06
  Scenario: Watch an install and come back to it
    When I confirm the install
    Then I see "Installing mods", "n of 28", "min left" and "Cancel"
    When I go to "Home" and back to "Mods"
    Then the install is still running
    And it ends with "28 mods installed" less the mods that ask questions

  @US-LISTS-07
  Scenario: Answer install questions, one mod after another
    Given the install has finished with 3 mods that ask questions
    When I click "Answer…"
    Then the install options dialog says "2 more mods after this"
    When I press Enter until the dialog closes
    Then the 3 mods are installed

  @US-LISTS-08
  Scenario: Download by hand and let the Toolbox pick the file up
    When I choose the filter "To download" and click "Open page" on a mod
    Then the row says "Waiting for the file" and the banner says "Watching your Downloads folder"
    And after a moment the row says "Found the file" and the mod is "In downloads"
    When the file is the wrong one
    Then the row says why and "It was not used", with "Open page again"

  @US-LISTS-09
  Scenario: See what is still missing when it is done
    Given an install has finished
    Then I see "Still to download", "Waiting for your answers" and "Plugins" "Sorted"
    When I click "Done"
    Then the summary is gone

  @US-LISTS-10
  Scenario: Pick an install up again after a stop or a restart
    When I cancel an install
    Then I see "Install stopped at" with "You cancelled it", "Discard" and "Resume"
    When I reload the page
    Then the stopped run is still there
    When I click "Resume"
    Then the install finishes

  @US-LISTS-11
  Scenario: Understand an install error
    Given the test situation "List install: disk fills up"
    When I install
    Then I see "Not enough space to go on" with "Copy details", "Free up space…" and "Try again"
    Given the test situation "List install: one mod fails"
    When I install
    Then the run ends and a row says "Failed" with "Retry" and "Skip"
    Given the game is running
    When I install
    Then I see "The Instance is in use"

  @US-LISTS-12
  Scenario: Start from a list in setup
    Given I am on step 6 of setup
    Then there are 6 profile cards of the same size
    When I choose "Beautiful list" and finish setup
    Then the profile "Beautiful list" is active and its plan is open

Feature: The Nexus key
  Background:
    Given Raul's Toolbox is set up

  @US-NEXUS-01
  Scenario: Save a Nexus key
    When I open Settings and the section "Nexus Mods"
    Then the key field is masked and "Get your key" is offered
    When I type a key and click "Save"
    Then I see "Saving…" and then "Checking…"
    And the field shows only dots and "Kept in" says "Your system keyring"
    And the key is not in the saved state

  @US-NEXUS-02
  Scenario: Know what the check says
    Then a Premium check shows "Premium", "Example account", "450 requests left this hour" and the "Planned" chip for automatic downloads (#685)
    Given the test situation "Nexus check: Free account"
    Then it shows "Free" and "By hand"
    Given the test situation "Nexus check: key refused"
    Then it shows "Nexus refused this key"
    Given the test situation "Nexus check: no connection"
    Then it shows "Not checked: no connection" and the key is kept

  @US-NEXUS-03
  Scenario: Replace or remove the key
    When I click "Replace"
    Then the field is shown and focused
    When I click "Remove…"
    Then the dialog "Remove the Nexus key?" says "Files you downloaded stay."
    Given the test situation "Key set by the environment"
    Then "Replace" and "Remove…" are off

  @US-NEXUS-04
  Scenario: Be asked for the key where a list needs it
    Given there is no key
    When I open "Beautiful"
    Then I see "Add your Nexus key"
    When I click "Add key…" and type a key and press Enter
    Then the dialog says "Premium account"

  @US-NEXUS-05
  Scenario: Download automatically with Premium (planned, not in raul yet, #685)
    Given a Premium key
    When I click "Download 20 mods"
    Then I see "Downloading", the speed in "MB/s", "of" the total size and "left"
    When I click "Pause"
    Then I see "Paused"
    When I click "Resume download"
    Then it goes on and ends with "20 files downloaded and checked"

  @US-NEXUS-06
  Scenario: Understand download problems (planned, not in raul yet, #685)
    Given the test situation "Download: a file is damaged"
    Then a run says "The file was damaged. Downloading it again"
    Given the test situation "Download: limit reached"
    Then a run says "Nexus limit reached" and "continues at"
    Given the test situation "Download: Premium ends"
    Then a run says "Your Premium ended" and "download by hand"

Feature: Import and export
  Background:
    Given Raul's Toolbox is set up
    And I am on "Mods" with the tab "Mod lists"

  @US-IMPORT-01
  Scenario: Import a Mod list from a file
    When I click "Import list…"
    Then I see "Drop a .toml file here" and "Browse…"
    When I pick "example-list.toml" and click "Check"
    Then I see "Checking the list" and then the preview with "Nothing has changed yet"
    And nothing is saved
    When a list is called "<img src=x onerror=alert(1)>"
    Then it is shown as that text and no image is made

  @US-IMPORT-02
  Scenario Outline: Understand why a file is refused
    When I check "<file>"
    Then I see "<title>"

    Examples:
      | file             | title                          |
      | shopping.toml    | This is not a TOML file        |
      | future-list.toml | This list uses another format  |
      | other-game.toml  | This list is for another game  |
      | empty.toml       | This file is empty             |
      | everything.toml  | This file is too big           |
      | broken-rules.toml| This list breaks 5 rules       |

  @US-IMPORT-03
  Scenario: A list with the same name
    Given "Example list" is in My lists
    When I check "example-list.toml" again
    Then I see "is already in the Toolbox" with "Replace it" and "Keep both"
    When I choose "Keep both" and click "Keep in My lists"
    Then "Example list 2" is in My lists

  @US-IMPORT-04
  Scenario: A list that needs TTW
    Given TTW is not added
    When I check "example-ttw.toml"
    Then "It needs Tale of Two Wastelands" is shown and "Install now…" is off but "Keep in My lists" works

  @US-IMPORT-05
  Scenario: Remove a list of my own
    When I open a list of my own and click "Remove list…"
    Then the dialog says "Mods you installed from it stay installed."
    When I confirm
    Then the list is gone

  @US-IMPORT-06
  Scenario: Export a profile as a Mod list
    When I click "Export profile…"
    Then I see "What goes in", "What stays out" and "2 mods without a Nexus id"
    When I click "Export"
    Then I see "Writing the list" and then "my-share.toml" with "never a mod file"

Feature: The extras
  Background:
    Given Raul's Toolbox is set up

  @US-EXTRA-01
  Scenario: Add-ons made by raul
    When I install "Street Lights TTW"
    Then a toast says "Raul added its add-on Raul Small Lamp Glow" and its row says "Made by raul"
    When I switch it off and install again
    Then it stays off
    When I remove it
    Then raul does not add it back

  @US-EXTRA-02
  Scenario: See file conflicts
    When I open the details of "NMC's Texture Pack"
    Then "Conflicts" says "214 files also in Ojo Bueno Texture Pack"

  @US-EXTRA-03
  Scenario: Window mode
    When I open Settings and "Game settings"
    Then "Window mode" offers "Fullscreen" and "Windowed"
    When I click "Windowed"
    Then it is saved for the profile

  @US-EXTRA-04
  Scenario: Copy details on an error
    When the damaged archive dialog is shown
    Then it has "Copy details"
    When I click "Copy details"
    Then a toast says "Details copied"

  @US-EXTRA-05
  Scenario: Make a bug report
    When I open Settings, "Advanced" and click "Make a bug report…"
    Then I see "What goes in", "What stays out" and "Hide mod and plugin names"
    When I click "Save the zip"
    Then I see "raul-bug-report.zip" and "Nothing was sent"

  @US-EXTRA-06
  Scenario: Find the TTW file in Downloads
    Given the test situation "TTW file not in Downloads"
    When I am on step 2 of the TTW flow
    Then I see "Not in your Downloads folder" with "Find it for me" and "Watch Downloads" and "Next" is off
    When I click "Watch Downloads"
    Then I see "Waiting for the file" and then "Found" and "Next" is on

  @US-EXTRA-07
  Scenario: Lock a plugin, undo a LOD setting, go back a Toolbox version
    When I click the lock button on a plugin in Load order
    Then the plugin shows "Locked" and Sort leaves it where it is
    When I change a LOD setting, click "Restore defaults" and confirm, then click "Undo restore"
    Then the setting is back
    Given the Toolbox was just updated
    When I click "Go back to" the earlier version on System and confirm
    Then the earlier version is shown

  @US-EXTRA-08
  Scenario: See the generated LOD on Mods
    Given LOD is built for the profile
    Then Mods has the row "Generated LOD" with the tag "Generated" and it is not counted as a mod
    When the mods change after the build
    Then the row says "LOD out of date"
    When I switch the row off
    Then its details say "It is off. A new run keeps it off."
    When I click "Delete…" and confirm
    Then the row is gone

  @US-EXTRA-09
  Scenario: Import a Mod Organizer 2 profile in setup
    Given I am on the profile step of setup
    When I click "Import a profile…" and pick a folder that is not Mod Organizer 2
    Then I see "not a Mod Organizer 2 instance" and nothing is imported
    When I pick a profile whose files disagree and click "Import"
    Then I see every finding with its code and "Nothing was written"
    When I pick a good profile and click "Import"
    Then I see the progress and then the folders, hard-linked and copied files and what was left out
    When I click "Use this profile"
    Then setup starts with that profile
