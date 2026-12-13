# SPDX-License-Identifier: GPL-3.0-only
# Area: tests (Stability tests, Benchmarks, Side by side, the log) and profiles (create, duplicate, rename, shared mods).
# Versions, reverting and deleting are in versions.feature. Stories: redesign/stories/tests.md.
Feature: Stability tests, benchmarks, side by side and profiles (raul demo)
  Background:
    Given Raul's Toolbox setup is finished
    And the profile "Beautiful" is active

  @US-TESTS-01
  Scenario: Run a stability test and see it pass
    Given I am on the "Stability tests" page and this version has not been tested yet
    Then the Stability test card reads "This version has not been tested yet." and "The test loads places and travels across the map, roughly 20 minutes. Run it before you rely on these mods."
    And no "not tested yet" snackbar shows on this page
    When I click "Run stability test"
    Then I see "Loading cells · 0 of 40" and a "Cancel" button
    And the card reads "Stability test running · <n> %" with a "Show test" button while the test runs
    When the run completes
    Then I see the toast "Stability test passed. This setup is now Tested stable"
    And a row "Passed" with "40 cells" appears in the stability history
    And the header shows "Tested stable"

  @US-TESTS-02
  Scenario: Cancel a running stability test
    Given a stability test is running
    When I click "Cancel"
    Then no toast is shown
    And no stability run is added

  @US-TESTS-03
  Scenario: A stability test crashes
    Given the stability scenario is set to fail
    When I click "Run stability test"
    And the run reaches its failure point
    Then I see the toast "Stability test crashed in Freeside. See the log"
    And a row "Crashed" appears with "in Freeside after 11 min"
    And the full log is open with the filter "Errors"

  @US-TESTS-04
  Scenario: Forget a known stable setup
    Given "Known stable versions" is open with one entry
    When I click "Forget" on the entry
    Then "Known stable versions · 0" is shown
    And "None yet. A passed test adds the setup here." is shown
    And no toast is shown

  @US-TESTS-05
  Scenario: A changed setup is untested again
    Given the setup is tested stable
    When I switch a mod off
    And I open the "Stability tests" page
    Then the Stability test card reads "This version has not been tested yet."
    And no "not tested yet" snackbar shows on this page
    And the card has the button "Run stability test"

  @US-TESTS-06
  Scenario: Run and cancel a benchmark
    Given I am on the "Benchmarks" page
    When I click "Run benchmark"
    Then I see "Running the benchmark route"
    When I click "Cancel"
    Then no toast is shown
    When I click "Run benchmark" and wait for the run to finish
    Then I see the toast "Benchmark done: <n> fps average"
    And the tiles "Average", "1 % low", "Frame time" and "Against <date>" are shown

  @US-TESTS-07
  Scenario: Take pictures and compare side by side
    Given I am on the "Side by side" page
    When I click "Take pictures"
    Then I see "Taking pictures · 1 of <n> places"
    When the run completes
    Then I see the toast "New pictures of Beautiful · <version>"
    And two pictures are shown with captions "A" and "B", each with its profile and version
    When I choose "Single"
    Then one picture is shown with the caption "B"

  @US-TESTS-08
  Scenario: Pick a place, search, and choose the world
    Given I am on the "Side by side" page
    When I type "freeside" in "Search places"
    Then I see the place "Freeside" in the place menu
    When I open the place menu and choose "Freeside"
    Then the place "Freeside" is shown in both pictures
    When Tale of Two Wastelands is installed
    Then the world choice "New Vegas" and "Capital Wasteland" is shown

  @US-TESTS-09
  Scenario: Zoom and reset a picture
    Given I am on the "Side by side" page
    When I scroll the mouse wheel up over a picture
    Then the zoom is 1.25x
    When I double-click the picture
    Then the zoom is 1x and the pan is centred
    When I click "8x"
    Then the "8x" chip is pressed

  @US-TESTS-10
  Scenario: Read and filter the log
    Given I am on the "Stability tests" page
    When I click "Full log"
    And I choose "Errors" in the "Log filter"
    Then only error lines are shown
    When I type "zzz-none" in "Search the log"
    Then I see "Nothing matches."

  @US-TESTS-13
  Scenario: Home banner runs the test on Stability tests
    Given the setup is untested
    When I open Home and click "Run stability test"
    Then the "Stability tests" page is open
    And "Stability test running · <n> %" is shown on the banner while it runs
    And "Show test" is shown instead of "Run stability test"

  @US-TESTS-14
  Scenario: Create a profile with a name in use
    When I open the Profile menu and click "New profile…"
    And I type "Beautiful" in "Name"
    And I click "Create"
    Then I see "A profile with that name exists."
    When I type "Test new" in "Name" and click "Create"
    Then "Test new" is the active profile and its Installed page lists every mod disabled

  @US-TESTS-15
  Scenario: Duplicate a profile
    When I open the Profile menu and click "Duplicate “Beautiful”…"
    Then I see "Copies mods, groups, load order, LOD and known stable versions. Test history starts fresh."
    When I type "Beautiful copy" in "Name" and click "Duplicate"
    Then "Beautiful copy" is the active profile
    And its mods, groups and load order are the same as "Beautiful"
    And its Benchmarks and Stability tests pages are empty

  @US-TESTS-16
  Scenario: Rename a profile
    When I open the Profile menu and click "Rename “Beautiful”…"
    And I type "Test renamed" in "Name" and click "Rename"
    Then the top bar reads "Profile Test renamed"

  @US-TESTS-19
  Scenario: Installed mods are shared between profiles
    Given the profiles "Vanilla+" and "Beautiful" exist
    Then both profiles list the same 344 installed mods
    And each profile has its own enabled mods
