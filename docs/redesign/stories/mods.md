# Mods: user stories (area `mods`)

Source: the clickable demo (index.html built from src/). Exact texts and rules are in the acceptance lists below;
Gherkin is in `redesign/features/mods.feature`. The Installed page has no tabs: Collections, Versions, Stability tests,
Benchmarks and Side by side are pages of their own (versions, tests and lists areas).

Profile used: Hardcore (7 of 344 enabled, TTW installed). Where a story needs a mod that is off or on, it says so.
Screens marked (new) are not captured yet; `scripts/mods.js` still walks the old tabs and must be rewritten.

### US-MODS-01 Search the installed mods
As a player, I want to type part of a mod's name or plugin file, so that I find it fast in a long list.
Acceptance:
- Typing in "Search mods" narrows the list at once; the match is on the mod name or any plugin file name, ignoring case.
- A search with no hit shows "No mods match “zzz”." and a "Clear filters" button.
- Clearing the box shows all groups again.
Screens: 01-search-no-match, 02-search-match-by-name, 03-search-match-by-plugin
Demo handlers: IN.q, A.clearFilt

### US-MODS-02 Filter the installed mods
As a player, I want to show only the enabled, disabled or attention mods, so that I can check one kind at a time.
Acceptance:
- Chips read "All 344", "Enabled 7", "Disabled 337", "Attention 0" (counts are the whole library and update with the profile).
- "Disabled" shows only disabled mods; "Attention" with zero hits shows "No mods match." (no quoted search text).
- "Clear filters" resets the filter to All and clears the search.
- Search and filter combine (Nevada + Enabled shows "No mods match “Nevada”.").
Screens: 04-filter-disabled (new), 05-filter-attention-empty
Demo handlers: A.filt, A.clearFilt

### US-MODS-03 See the built-in engine group
As a player, I want to see which script extenders and fixes ship inside the engine, so that I do not install them twice.
Acceptance:
- "Built into the engine" group is closed at first, with the count 9 and the tag "Always enabled" (lock icon).
- Opening it lists 9 rows with tags "Built in" (green) or "In progress" (blue).
- Each row has two icon buttons: "Original mod: <name>" and "Our version of <name>". They show toasts "<name>: the original mod’s page opened in your browser" and "<name>: our version’s source opened in your browser".
- The search box filters these rows too.
Screens: 06-builtin-open
Demo handlers: A.sec (builtin), A.openLink

### US-MODS-04 See a mod's bundled plugins
As a player, I want to see which plugin files a mod brings, so that I know what goes into the load order.
Acceptance:
- Opening a mod's details lists its plugin files in monospace; a mod with no plugins says "None · files only" (asset mods) or "None · an engine plugin" (DLL mods).
- A mod with two plugins lists both.
- The plugin note stored in the data is not shown on this page.
Screens: 07-bundled-plugins-details
Demo handlers: A.rowOpen

### US-MODS-05 Turn Tale of Two Wastelands off and check for an update
As a player, I want to turn TTW off for this profile and check for a new TTW, so that I keep the Fallout 3 content under control.
Acceptance:
- The TTW group (heading "TALE OF TWO WASTELANDS") has a switch; its first row "Tale of Two Wastelands" has a switch, the tag "Bundle" and the version "3.4".
- Switching TTW off shows no toast (the change is in the header Undo and the changes bar). Its details say "Disabled" with "Plain New Vegas. TTW stays installed."
- "Check for TTW update" shows a spinner for about 1.5 s, then the toast "TTW 3.4 is the newest" (or "TTW 3.4.1 is ready" when an update exists).
- With an update available (scenario panel "TTW update") the row shows the tag "Update available" and the details button becomes "Update TTW…", which opens the TTW flow at its Install step.
Screens: 08-ttw-off, 09-ttw-checked, 10-ttw-update-available
Demo handlers: A.ttwToggle, A.ttwCheck, scenario panel (TTW update)

### US-MODS-06 Install Tale of Two Wastelands when it is not installed yet
As a player who skipped TTW in setup, I want to add it from the Installed page, so that I can use it later.
Acceptance:
- The TTW group shows one row: the name "Tale of Two Wastelands", subtitle "Fallout 3 inside New Vegas", tag "Not installed", and "Install…" (primary). The group count is 1.
- There is no switch while TTW is not installed.
- "Install…" opens the Install Tale of Two Wastelands flow (US-PAGES-16).
Screens: 47-ttw-not-added
Demo handlers: A.ttwStart

### US-MODS-07 Create a group
As a player, I want to make my own group, so that mods sit together by purpose.
Acceptance:
- "New group" opens the dialog "New group" with field "Name" (max 40 characters). "Create group" is disabled while empty.
- A name already used (any case) shows "A group with that name exists." under the field and does not create.
- A valid name creates the group above Ungrouped and opens it.
- Cancel closes without creating; Enter submits.
Screens: 11-new-group-empty, 12-new-group-duplicate, 13-new-group-created
Demo handlers: A.newGroup, A.nameOk, IN.dlgName

### US-MODS-08 Rename a group
As a player, I want to rename a group, so that its name says what it holds.
Acceptance:
- The group options menu item "Rename…" (not offered for Ungrouped) opens "Rename group" with the current name and the button "Rename".
- A name used by another group shows "A group with that name exists."
- A valid name renames the group. No toast is shown.
Screens: 14-rename-group (new)
Demo handlers: A.grpRename, A.nameOk

### US-MODS-09 Delete a group keeps its mods
As a player, I want to delete a group without losing its mods, so that I can tidy the list.
Acceptance:
- "Delete group…" opens "Delete the group “<name>”?". The text names where the mods go: "Its mods move to Ungrouped. Nothing is uninstalled." for the group above Ungrouped, otherwise "Its mods join <group below>, the group below, and keep their priority. Nothing is uninstalled."
- Cancel keeps the group. "Delete group" removes it and its mods are listed under the group that took them.
- Ungrouped cannot be renamed or deleted.
Screens: 15-delete-group-ask (new), 16-delete-group-done (new)
Demo handlers: A.grpDelete, doDeleteGroup

### US-MODS-10 Fold a group and switch all of its mods
As a player, I want to fold a group and switch all its mods at once, so that I manage a group as one thing.
Acceptance:
- Clicking the group heading folds or opens it; a folded group lists no mod rows.
- The group switch is on when all its mods are enabled, mixed when some are, and off when none are. Switching it changes every mod of the group. No toast is shown.
Screens: 17-group-folded (new), 18-group-switched (new)
Demo handlers: A.grpFold, A.grpToggle

### US-MODS-11 Move a group up and down
As a player, I want to move a group up or down, so that the list follows my order.
Acceptance:
- The group options menu offers "Move up" and "Move down"; "Move up" is disabled for the first group, "Move down" for the last.
- Alt+Down on the focused group heading moves it one place down.
Screens: 19-group-menu-move (new)
Demo handlers: A.grpMove, A.grpMenu

### US-MODS-12 Reorder groups by dragging
As a player, I want to drag a group by its grip, so that I can reorder it by sight.
Acceptance:
- Dragging the grip shows a ghost labelled "Moving group" and a drop line.
- Releasing places the group at the drop line.
Screens: 20-group-drag (new)
Demo handlers: drag state U.drag, moveGroup

### US-MODS-13 Close the group options menu
As a player, I want Escape to close a menu I opened by mistake.
Acceptance:
- Escape closes the group options menu and returns focus to its button.
Screens: 21-menu-closed (new)
Demo handlers: menu key handling

### US-MODS-14 Switch a mod off and undo it from the page header
As a player, I want to switch a mod off and take it back, so that I can try a change safely.
Acceptance:
- Switching a mod shows the row as "disabled" (checkbox label "<name> disabled"). No toast is shown.
- The header action bar shows "Undo" (title "Undo: <name> disabled") and the bar "You have unsaved changes" with "View changes" appears.
- "Undo" puts the mod back; when nothing is left to undo the "Undo" button is gone.
Screens: 22-switched-off-undo-header (new), 23-undo-done (new)
Demo handlers: A.modToggle, A.undo

### US-MODS-15 Open and close a mod's details
As a player, I want to open a mod's details with a click on its name, so that I see what it does.
Acceptance:
- Details show "What it does", "Plugins", "Installed", "Size" and "Group".
- A second click on the name closes them.
Screens: 24-details-open (new)
Demo handlers: A.rowOpen

### US-MODS-16 Move a mod up or down
As a player, I want to move a mod with buttons or the keyboard, so that the load order is mine.
Acceptance:
- The details have the buttons "Up", "Down" and "Remove…"; "Up" moves the mod one row higher (tooltip "Move up (Alt+Up)").
- Alt+Down on the focused name moves it one row lower and keeps the focus.
Screens: 25-mod-moved-up (new)
Demo handlers: A.modMove, moveModBy

### US-MODS-17 Drag a mod into another group
As a player, I want to drag a mod onto another group header, so that I can file it there.
Acceptance:
- Dragging the grip shows a ghost "Moving" and a drop line in the target group.
- Releasing puts the mod into that group.
Screens: 26-mod-dragged (new)
Demo handlers: dropMod, U.drag

### US-MODS-18 Choose a mod's group in its details
As a player, I want to pick a mod's group from a list, so that I do not need to drag.
Acceptance:
- The "Group" list in the details lists all 12 groups (Ungrouped included).
- Choosing a group moves the mod into it; the row moves to that group. No toast is shown.
Screens: 27-group-list (new)
Demo handlers: IN.modGroup

### US-MODS-19 Remove a mod from all profiles
As a player, I want to delete a mod for good, and see which profiles it leaves, so that I do not lose a profile by accident.
Acceptance:
- "Remove…" in the details opens "Delete <name>?" with "It is deleted from this device: its files and plugins go. The archive stays in your downloads, and Undo brings it back."
- The text "The mod will be removed from the following profiles:" lists each profile with "No version uses it" or the number of versions that use it.
- Cancel keeps the mod. "Delete mod" removes it; the toast "Deleted <name>" with "Undo" appears. "Undo" brings it back.
Screens: 28-remove-ask (new), 29-removed-toast (new)
Demo handlers: A.modRemove, A.doRemoveMod, A.undo

### US-MODS-20 See a missing master
As a player, I want to see that a patch needs a mod that is off, so that I enable the right one.
Acceptance:
- The install review of a patch warns "B42 Optics - WRP.esp requires WeaponRetexture.esp" and "It won’t load until that mod is enabled."
- After install the row shows the red tag "Requires WeaponRetexture.esp"; enabling the needed mod removes the tag.
Screens: 30-install-warning (new), 31-missing-master-tag (new)
Demo handlers: A.install, A.modToggle

### US-MODS-21 See the Installed badge appear and clear
As a player, I want the sidebar to tell me that mods need attention, so that I do not have to look.
Acceptance:
- The "Installed" sidebar item shows a badge with the count and the tooltip "1 mod needs attention" (plural for more).
- The badge clears when the attention is solved.
Screens: 32-badge-mods (new), 33-badge-cleared (new)
Demo handlers: sideHTML (bdg.mods)

### US-MODS-22 Respond to an untested change
As a player, I want to be told when the setup has not been tested, and to hide that for now, so that I can work.
Acceptance:
- The card reads "This version hasn't been tested yet." with "A 20-minute test checks these mods in this order." and the buttons "Not now", "Revert to last stable version" (only when a passed test exists for an earlier version) and "Run stability test".
- "Not now" hides the card for this exact setup without a toast. Switching a mod changes the setup, so the card returns.
- While a test runs the card reads "Stability test running · <n> %" with "Show test".
Screens: 34-untested-card (new), 35-untested-hidden (new)
Demo handlers: recCard, A.recDismiss, A.stabGo

### US-MODS-23 A removal says so with an Undo toast, a switch does not
As a player, I want removals to be undoable from a toast, and simple switches to stay quiet.
Acceptance:
- A switch of a mod, group or plugin shows no toast.
- A removal (Deleted …) and an install (Installed …) show a toast with "Undo". The toast closes with its X.
- The header "Undo" stays for the last change of the page until it is used.
Screens: 36-removal-toast (new)
Demo handlers: change(), toast(), A.undo

### US-MODS-24 An empty profile tells me to install a mod
As a player, I want an empty profile to point me at the install button.
Acceptance:
- With no mods in the profile the page shows the banner "No mods in <profile> yet" with "Install one from an archive. The engine already has the script extenders built in." and "Install mod…".
Screens: 37-empty-profile (new)
Demo handlers: modList (empty banner)

### US-MODS-25 A new profile starts with every mod disabled
As a player, I want a new profile to start clean while the installed mods stay shared.
Acceptance:
- "New profile…" in the Profile menu opens "New profile" with the text "Starts with every mod disabled. Your installed mods are shared."
- After "Create" the Installed page shows "0 of 344 enabled", "Enabled 0" and "Disabled 344"; every mod is listed and disabled. The empty banner is not shown.
Screens: 38-new-profile-disabled (new)
Demo handlers: A.profNew, nameOk (profNew)

### US-MODS-26 Install a mod with install options and review it
As a player, I want to install an archive with options, so that I pick what I need.
Acceptance:
- "Install mod…" shows "Archives in your download folder. Pick one." and "Next" is disabled until an archive is picked.
- An archive with options shows "Page 1 of 2" and "Back" / "Next" through each page.
- The review shows "Install <name>" with the options chosen.
- "Install" shows "Installing <name>" with "Cancel" and then the toast "Installed <name>" with "Undo".
Screens: 39-install-pick (new), 40-install-options (new), 41-install-review (new), 42-install-done (new)
Demo handlers: A.install, A.instNext, A.instBack, A.instGo

### US-MODS-27 A plain archive skips the options and Browse explains itself
As a player, I want a plain archive to go straight to review, and Browse to say what happens.
Acceptance:
- A plain archive shows "Plugins go to the end of the load order. Sort puts them in place." on review.
- "Browse…" shows the toast "Your file browser opened" and the picker closes after the system dialog.
Screens: 43-install-plain (new), 44-browse-toast (new)
Demo handlers: A.openLink (archive browse)

### US-MODS-28 See a broken archive
As a player who downloaded a split archive, I want to be told what to do.
Acceptance:
- A part of a split download shows "This archive is damaged" with "It looks like part of a split download. Download the whole file again, then install it."
- "Pick another" returns to the picker.
Screens: 45-install-damaged (new)
Demo handlers: ARCH damaged entries

### US-MODS-29 Cancel an install in progress
As a player, I want to stop an install and keep the review.
Acceptance:
- While installing, a click outside or Escape does not close the dialog.
- "Cancel" returns to the review step "Install <name>"; Escape then closes it.
Screens: 46-install-busy (new)
Demo handlers: A.instCancel

### US-MODS-30 Find a mod with Ctrl K and jump to it
As a player, I want to find a mod from anywhere and open its details.
Acceptance:
- Ctrl K opens "Search" with the field "Pages, actions, profiles, mods".
- Typing a mod name lists it labelled "Mod"; Enter opens the Installed page with the row's details open.
- No hit shows "Nothing found."
Screens: 48-palette-mod (new)
Demo handlers: A.palette, palItems, A.palGo

### US-MODS-31 Installed has no tabs; the other mod pages are in the MODS group
As a player, I want each mod page on its own, so that I do not hunt through tabs.
Acceptance:
- The Installed page has no tabs.
- The MODS group of the sidebar lists "Installed", "Collections", "Versions", "Load order", "LOD" and "Side by side", in that order.
- Each item opens its own page with its own title.
Screens: 49-sidebar-mods-group (new)
Demo handlers: NAV

### US-MODS-32 The generated LOD is a group row in Installed
As a player, I want the LOD I built to show as a mod, so that I can switch it off or regenerate it.
Acceptance:
- After a LOD build the group "GENERATED LOD" has the row "Generated LOD (<profile>)" with the tag "Generated".
- A stale LOD shows the tag "LOD out of date"; a reused LOD shows "Up to date · reused from <profile · version>".
- Its switch disables it; the tag "Disabled" shows and the LOD is not deleted.
- Its details say what it is and offer "Delete…" (confirm "Delete the generated LOD?") and "Regenerate…", which opens the LOD page.
Screens: 50-generated-lod-row (new)
Demo handlers: genRow, genToggle, genDelete (extra hooks)

### US-MODS-33 The Tale of Two Wastelands group lists its DLC switches
As a player, I want to switch the TTW parts one by one, so that I pick the DLC I play.
Acceptance:
- The group lists "Operation Anchorage", "The Pitt", "Broken Steel", "Point Lookout" and "Mothership Zeta", each tagged "Fallout 3 DLC" with its own switch.
- "Fallout 3" and "TTW core files" show "Always enabled with TTW" and a lock.
- The group switch reads mixed when some DLC is off and off when TTW is off.
Screens: 51-ttw-group-parts (new)
Demo handlers: A.ttwPart, A.ttwToggle
