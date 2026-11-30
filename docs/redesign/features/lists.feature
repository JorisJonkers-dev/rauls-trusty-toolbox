# SPDX-License-Identifier: GPL-3.0-only
# Area: lists (Collections, the Nexus key, import and export, the extras)
# Source stories: redesign/stories/lists.md. Exact UI text in quotes.
# Background is the demo state after setup: TTW installed, a profile "Mine" with its mods off.
# The Nexus check says "Premium" unless a test situation (Ctrl+Shift+D) says otherwise.

Feature: Collections
  Background:
    Given Raul's Toolbox is set up with the profile "Mine" and TTW installed and on
    And I am on the Collections page

  @US-LISTS-01
  Scenario: Choose a collection
    Then I see "Bundled with the Toolbox" with "Beautiful", "332 mods" and a size
    And "My collections" says "No collections of your own yet."
    And I see "Import a collection…" and "Import from Nexus…"
    When I press Tab until "Beautiful" is focused and press Enter
    Then the plan of "Beautiful" is open and "Back to Collections" is focused
    When I press Enter
    Then the collections are shown and "Beautiful" is focused

  @US-LISTS-02
  Scenario: See what a collection has and what it lacks
    When I open "Beautiful"
    Then the tiles read "Present", "Ready to install", "To download" and "Disabled"
    And each row shows its number, its name and where to get it
    When I click the number of a row
    Then its file name, size and place in the collection are shown

  @US-LISTS-03
  Scenario: Find a mod in a long collection
    When I open "Beautiful"
    And I search for "a"
    Then at most 120 rows are shown and "Show … more" is offered
    When I choose the filter "Disabled"
    Then 2 rows are shown with "Replaced by the LOD the Toolbox builds"

  @US-LISTS-04
  Scenario: A collection that needs Tale of Two Wastelands
    Given TTW is not installed
    When I open "Beautiful"
    Then "Beautiful requires Tale of Two Wastelands" offers "Install TTW…" and "Install" is off

  @US-LISTS-05
  Scenario: Know what an install changes
    When I open "Beautiful" and click "Install 28 mods…"
    Then the dialog "Install 28 mods into Mine?" says "Nothing is removed" and "28 mods, in collection order"
    When I press Escape
    Then nothing changed

  @US-LISTS-06
  Scenario: Watch an install and come back to it
    When I confirm the install
    Then I see "Installing mods", "n of 28", "min left" and "Cancel"
    When I go to "Home" and back to "Collections"
    Then the install is still running
    And it ends with the toast "Installed 28 mods from Beautiful" less the mods that ask questions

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
    Then I see "The Instance is in use" with "Copy details" and "Try again"

  @US-LISTS-12
  Scenario: Start from a collection in setup
    Given I am on step 6 of setup
    Then there are 5 profile cards of the same size
    When I choose "Beautiful" and finish setup
    Then the profile "Beautiful" is active and the Home page is shown

  @US-LISTS-13
  Scenario: Install a collection's mods on the Mods step of setup
    Given I chose "Beautiful" and I am on the Mods step of setup
    Then the header shows "Setup · step 6 of 8"
    And the page reads "Raul gets the mods of Beautiful and installs them in order."
    And the Nexus Mods section is open and no key prompt is shown
    And the tiles read "Ready to install" 28 and "To download" 289
    And "Next: 317 mods missing" is disabled
    When I press "Skip for now"
    Then the LOD step is shown with "Later: finish the mods first"

  @US-LISTS-14
  Scenario: Add a collection from a Nexus link into a new profile
    When I press "Add from Nexus…" and press "Use an example link"
    And I press "Check"
    Then I see "Checking the link" and then the preview with "Curator" and "Downloads"
    When I choose "New profile with everything enabled" and press "Add collection"
    Then the card reads "Adding" and the name of the collection
    And the rows "Download", "Install", "Sort the load order" and "Build the LOD" are shown
    When the run finishes
    Then the banner reads "is in" the new profile
    And "Done" closes it

  @US-LISTS-14
  Scenario: A link that is not a New Vegas collection is refused
    When I press "Add from Nexus…"
    And I type "https://example.com/not-a-collection" and press "Check"
    Then I see "This is not a link to a New Vegas collection on Nexus Mods"

  @US-LISTS-14
  Scenario: Import from Nexus in an empty collections list opens the same dialog
    Given "My collections" is empty
    When I press "Import from Nexus…"
    Then the dialog "Add from Nexus" is shown

  @US-LISTS-15
  Scenario: Add a Nexus collection without Premium
    Given there is no Nexus key
    When I add a collection from a Nexus link
    Then the first row reads "Download by hand" with "n of N here"
    And "Cancel" and "Show the collection" are offered
    When all its files are in my downloads
    Then the toast reads "All the files are in your downloads"
    And the run goes on

  @US-LISTS-16
  Scenario: Update a collection from Nexus to a newer revision
    Given a Nexus collection shows "Revision 12" with "Update to 13"
    When I press "Update to 13"
    Then the add card runs again for the collection in its profile
    And the row reads "Revision 13"

  @US-LISTS-17
  Scenario: Enable the mods of a collection for the current profile from its list
    Given "Beautiful" has 10 mods already in the profile
    When I tick the check box of a mod in the plan
    Then the mod is enabled in the profile and the header reads "N enabled in <profile>"
    When I press "Enable all for <profile>"
    Then every installed mod of the collection is enabled
    And "Enable all" is disabled because all of them are enabled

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
    Then a Premium check shows "Premium", "Example account", "450 requests left this hour, 19,400 today" and "Automatic" for downloads
    And the toast reads "Key checked: Premium account"
    Given the test situation "Nexus check: Free account"
    Then it shows "Free" and "By hand"
    Given the test situation "Nexus check: key refused"
    Then it shows "Nexus refused this key"
    Given the test situation "Nexus check: no connection"
    Then it shows "Not checked" with "No connection to Nexus. The key is kept."

  @US-NEXUS-03
  Scenario: Replace or remove the key
    When I click "Replace"
    Then the field is shown and focused
    When I click "Remove…"
    Then the dialog "Remove the Nexus key?" says "Files you downloaded stay."
    Given the test situation "Key set by the environment"
    Then "Replace" and "Remove…" are off and it says "Set outside the Toolbox"

  @US-NEXUS-04
  Scenario: Be asked for the key where a collection needs it
    Given there is no key
    When I open "Beautiful"
    Then I see "Add your Nexus key"
    When I click "Add key…" and type a key and press Enter
    Then the dialog says "Premium account"

  @US-NEXUS-04
  Scenario: A free account is told once to download by hand
    Given a Free key
    When I open "Beautiful"
    Then I see "Free account: download by hand" with "Got it"

  @US-NEXUS-05
  Scenario: Download a collection's files automatically with Premium
    Given a Premium key
    When I click "Download 20 mods"
    Then I see "Downloading", the speed in "MB/s", "of" the total size and "left"
    When I click "Pause"
    Then I see "Paused"
    When I click "Resume download"
    Then it goes on and ends with "20 files downloaded and checked"

  @US-NEXUS-06
  Scenario: Understand download problems
    Given the test situation "Download: a file is damaged"
    Then a run says "The file was damaged. Downloading it again"
    Given the test situation "Download: limit reached"
    Then a run says "Nexus limit reached" and "The Toolbox continues at"
    Given the test situation "Download: Premium ends"
    Then a run says "Your Premium ended" and "download by hand"

Feature: Import and export
  Background:
    Given Raul's Toolbox is set up
    And I am on the Collections page

  @US-IMPORT-01
  Scenario: Import a collection from a file
    When I click "Import collection…"
    Then I see "Drop a .toml file here" and "Browse…"
    When I pick "example-list.toml" and click "Check"
    Then I see "Checking the collection" and then the preview with "Nothing has changed yet"
    And nothing is saved
    When I check "html-name.toml"
    Then the collection is shown as "<img src=x onerror=alert(1)>" and no image is made

  @US-IMPORT-02
  Scenario Outline: Understand why a file is refused
    When I check "<file>"
    Then I see "<title>"

    Examples:
      | file              | title                                  |
      | shopping.toml     | This is not a TOML file                |
      | future-list.toml  | This collection uses another format    |
      | other-game.toml   | This collection is for another game    |
      | empty.toml        | This file is empty                     |
      | everything.toml   | This file is too big                   |
      | broken-rules.toml | This collection breaks 5 rules         |

  @US-IMPORT-03
  Scenario: A collection with the same name
    Given "Example list" is in My collections
    When I check "example-list.toml" again
    Then I see "is already in the Toolbox" with "Replace it" and "Keep both"
    When I choose "Keep both" and click "Keep in My collections"
    Then "Example list 2" is in My collections

  @US-IMPORT-03
  Scenario: The bundled Beautiful can only be kept beside a copy
    When I check "beautiful-edit.toml"
    Then I see "It comes with the Toolbox. Keep both." and no "Replace it"

  @US-IMPORT-04
  Scenario: A collection that needs TTW
    Given TTW is not installed
    When I check "example-ttw.toml"
    Then "It requires Tale of Two Wastelands" is shown and "Install now…" is off but "Keep in My collections" works

  @US-IMPORT-05
  Scenario: Remove a collection of my own
    When I open a collection of my own and click "Remove collection…"
    Then the dialog says "Mods you installed from it stay installed."
    When I confirm
    Then the collection is gone

  @US-IMPORT-06
  Scenario: Export a profile as a collection
    When I click "Export profile…"
    Then I see "What goes in", "What stays out" and "2 mods without a Nexus id"
    When I click "Export"
    Then I see "Writing the collection" and then "my-share.toml" with "never a mod file"

Feature: The extras
  Background:
    Given Raul's Toolbox is set up

  @US-EXTRA-01
  Scenario: Add-ons made by raul
    When I install "Street Lights TTW"
    Then a toast says "Raul installed its add-on Raul Small Lamp Glow" and its row says "Made by raul"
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
    When I open "Game settings" and the Display card
    Then "Window mode" offers "Fullscreen", "Borderless" and "Windowed"
    When I click "Windowed" and click "Save changes"
    Then the bar "Unsaved settings" is gone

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
    When I am on step 2 of the TTW page
    Then I see "Not found" with "Browse…" and "Find" and "Install TTW" is off
    When I click "Find"
    Then I see "Watching Downloads" and "Waiting for the file"
    And then the toast reads "arrived in your Downloads" and the row reads "Found"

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
  Scenario: See the generated LOD on Installed
    Given LOD is built for the profile
    Then Installed has the group "Generated LOD" with the row "Generated LOD (Mine)" tagged "Generated" and it is not counted as a mod
    When the mods change after the build
    Then the row says "LOD out of date"
    When I switch the row off
    Then the row shows "Disabled" and its details say "It is disabled. A new run keeps it disabled."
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
    Then the profile step shows the profile "from Mod Organizer 2" with "Change" and setup starts with that profile
