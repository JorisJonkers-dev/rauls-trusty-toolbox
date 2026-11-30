# User stories: versions (Versions page, changes bar, View changes, revert, delete, sizes, LOD reuse)

Source: the clickable demo: `pages.js` (versionBar, vchanges, changesDlg, PAGES.vers, versionsTab), `actions.js`
(vChanges, vlineUndo, vDiscard, vSaveCur, vCreateStart, vCreateOk, vRevert, doRevert, vDelete, doVDelete,
profDelete, doDeleteProfile), `core.js` (recordVersion, saveVersion, delInfo, lodReuse, vSize, vShare).
Gherkin: `redesign/features/versions.feature`.

A version is made only when the player saves. A change marks the profile as changed (the changes bar); the bar's
"View changes" opens the dialog where the player saves, creates a version, or discards.

Setup used: profile Beautiful with two versions, "First version" and "Wasteland Flora Overhaul enabled" (current).
Screens marked (new) are not captured yet.

### US-VERS-01 A change is not a version until I save it
As a modder, I want my changes to wait until I name them, so that I do not fill the list with half-finished states.
Acceptance:
- Switching a mod adds no version. The bar "You have unsaved changes" with "View changes" appears.
- Saving under a new name from the dialog adds the version, makes it current, and hides the bar.
Screens: 90-changes-bar (new), 91-versions-after-create (new)
Demo handlers: A.modToggle, A.vChanges, A.vCreateStart, A.vCreateOk

### US-VERS-02 View changes lists what changed in sections
As a modder, I want to see exactly what changed before I save it.
Acceptance:
- The dialog "Changes to <profile>" has one section per kind of change, each with its count: "Mods added", "Mods removed", "Enabled or disabled", "Load order", "Groups", "Plugins", "LOD settings", "Tale of Two Wastelands" (only those that changed).
- A line shows the name and the old value "→" the new value (for example "NMC's Texture Pack" with "disabled → enabled").
- A section header folds its lines.
- The buttons are "Discard all", "Create new version…" and "Save to <current version name>".
Screens: 92-view-changes (new), 93-view-changes-folded (new)
Demo handlers: A.vChanges, A.vcFold, vchanges()

### US-VERS-03 Undo one change in the dialog, then discard the rest
As a modder, I want to take back one change and keep the others.
Acceptance:
- Each line of a plain switch has an undo icon with the tooltip "Undo this change"; pressing it reverts only that change and the dialog lists the rest.
- "Discard all" reverts the profile to its current version, drops the unsaved changes, and hides the bar. No version is added.
Screens: 94-view-changes-undo-line (new), 95-discard-all (new)
Demo handlers: A.vlineUndo, A.vDiscard

### US-VERS-04 Save the changes into the current version
As a modder, I want to save a small change into the version I am on, without making a new one.
Acceptance:
- "Save to <current version name>" updates the current version in place: the number of versions is the same, the name stays and the summary is updated.
- The bar is gone.
Screens: 96-save-to-current (new)
Demo handlers: A.vSaveCur, saveVersion(null)

### US-VERS-05 Create a new version with a name
As a modder, I want to name a version when I keep a state.
Acceptance:
- "Create new version…" opens "Create new version" with the text "The current mods, order and game settings are kept under this name. <current> stays as it was." and the field "Name" (max 40 characters).
- "Create" is disabled while the name is empty. A name already used (any case) shows "A version with that name exists." and does not create.
- A new name creates the version as current; "Back" returns to the list of changes.
Screens: 97-create-version (new), 98-create-version-duplicate (new)
Demo handlers: A.vCreateStart, A.vCreateBack, A.vCreateOk, IN.vcName

### US-VERS-06 Read the Versions page
As a modder, I want to see every saved point of this profile.
Acceptance:
- The header reads "Versions of <profile>", "<n> versions · <size>" and the chip "Tested stable" or "Not tested yet".
- The intro reads "Saved points of this profile. Go back to any of them."
- Versions are listed newest first. Each row shows the name, the date and time, the summary and the size at the right.
- The current version has the tag "Current"; a benchmark has its fps tag; the status chip is "Stable", "Crashed" or "Not tested".
- Clicking a row opens its details: "Mods" ("<n> of <m> enabled", " · TTW" when on), "Plugins", "Stability" and "Benchmark".
Screens: 99-versions-page (new), 100-version-details (new)
Demo handlers: PAGES.vers, versionsTab, A.vexp

### US-VERS-07 Revert to an older version
As a modder, I want to go back to an earlier state, with a warning and a way out.
Acceptance:
- "Revert…" on an older version opens "Revert to <name>?" with "Mods, order and game settings become “<summary>” again. Other versions stay in the list." and "Changes you have not saved are dropped." when there are unsaved changes.
- Escape or "Cancel" changes nothing. "Revert" makes that version current; every version stays listed.
Screens: 101-revert-ask (new), 102-reverted (new)
Demo handlers: A.vRevert, A.doRevert

### US-VERS-08 Go back to a later version
As a modder who reverted too far, I want to go forward again.
Acceptance:
- A version newer than the current one shows "Use this version…" instead of "Revert…".
- The dialog "Go to <name>?" has the button "Use this version".
Screens: 103-use-later-version (new)
Demo handlers: A.vRevert (later)

### US-VERS-09 Revert to the last stable version from the banner
As a modder whose setup is untested, I want to go back to the last version that passed.
Acceptance:
- The untested card shows "Revert to last stable version" only when an earlier version passed a test.
- It opens the "Revert to <name>?" dialog for that version; Escape changes nothing.
Screens: 104-revert-last-stable (new)
Demo handlers: A.vRevertStable, lastStable

### US-VERS-10 Deleting a version says what goes and what stays
As a modder who wants space back, I want to know what a delete frees and what it leaves in other profiles.
Acceptance:
- "Delete version…" (not offered on the current version) opens "Delete “<name>”?" with "Frees <size>".
- The rows are: "This version" (Deleted), each LOD build it used ("LOD build · <quality> · <size>") as "Deleted" or "Kept, used by <profile · version>", "Picture sets" and "Benchmarks and stability tests" as "Deleted".
- "Delete version" removes the version, its pictures, benchmarks and tests; the current version is unchanged.
Screens: 105-delete-version-ask (new), 106-delete-version-done (new)
Demo handlers: A.vDelete, A.doVDelete, delInfo

### US-VERS-11 The current version cannot be reverted to or deleted
As a modder, I want the version I am on to be safe from a stray click.
Acceptance:
- The current version row has no "Revert…", "Use this version…" or "Delete version…" button.
Screens: (covered by 99-versions-page)
Demo handlers: versionsTab (cur)

### US-VERS-12 Deleting a profile says what goes and what stays
As a player who no longer needs a profile, I want the delete to show each thing it removes.
Acceptance:
- "Delete “<name>”…" in the Profile menu opens "Delete “<name>”?" with "Frees <size>".
- The rows are "Versions" (Deleted), LOD builds (Deleted or "Kept, used by …"), "Picture sets" and "Benchmarks and stability tests" (Deleted).
- The text "Installed mods stay. Other profiles can use them." is shown.
- "Delete profile" removes the profile; the first remaining profile becomes active. No toast is shown.
Screens: 107-delete-profile-ask (new)
Demo handlers: A.profDelete, A.doDeleteProfile, delInfo

### US-VERS-13 Delete is disabled for the only profile
As a player with one profile, I want the delete item to be unavailable.
Acceptance:
- With one profile, "Delete “<name>”…" in the Profile menu is disabled.
Screens: (covered by 108-profile-menu, new)
Demo handlers: menuHTML (prof)

### US-VERS-14 Version sizes add up the LOD once
As a player with limited disk space, I want sizes that do not double count shared LOD.
Acceptance:
- Each version shows its size at the right: the LOD builds it uses, plus its pictures and a small amount for its files.
- The profile header shows the total, counting a LOD that several versions or profiles share once.
- Hovering a version's size shows "Shared: its LOD is also used by <profile · version>. Shared data counts once in the total." or "Its own files".
Screens: 109-version-sizes (new)
Demo handlers: vSize, vShare, profSize

### US-VERS-15 A LOD build that matches another one is reused
As a player who makes the same setup in two profiles, I want the LOD built once.
Acceptance (from the demo source; not yet walked in a script):
- When a profile's mods and quality match an existing LOD build, that build is used and no build runs.
- The LOD page reads "Up to date" with "Reused from <profile · version>. No rebuild needed."
- The generated LOD row in Installed reads "Up to date · reused from <profile · version>".
Screens: 110-lod-reused (new)
Demo handlers: lodRecord, lodReuse, lodSrc

### US-VERS-16 The changes bar shows on the pages where changes can be made
As a player, I want the unsaved state visible wherever I make changes.
Acceptance:
- The bar "You have unsaved changes" with "View changes" shows on Home, Installed, Collections, Versions, Benchmarks, Stability tests, Side by side, Load order, LOD, Settings and Game settings.
- It is not shown on System or Doctor.
- While game settings are being edited, the bar reads "Unsaved settings" instead (US-GAME-03).
Screens: 111-bar-on-load-order (new)
Demo handlers: versionBar
