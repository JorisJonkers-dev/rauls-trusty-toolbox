<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Raul's Toolbox: the design standard

The clickable demo in [`demo/index.html`](demo/index.html) is the **golden standard for all design work on Raul's Toolbox**. The GUI is built to look and behave like it: layout, colours, wording, flows and keyboard handling. Where the app and the demo differ, the demo wins unless a later decision in this folder says otherwise. Change the design by changing the demo first (sources in [`demo/src/`](demo/src), built with `demo/build.sh`), then the app.

Open `demo/index.html` in a browser. It starts with the setup wizard and keeps its state in the browser, like a first start of the real app. Everything is clickable; data is mocked.

## Rules

- A 1280x720 desktop window. Sidebar in three groups: PLAY (Home, Benchmarks, Stability tests, Game settings), MODS (Installed, Collections, Versions, Load order, LOD, Side by side) and SYSTEM (System, Doctor, Settings), with badges on Installed, Load order, LOD and System when something needs doing, and on Doctor after a run. The profile switcher and Play live only in the top bar.
- Cool blue-grey dark with a teal accent; warnings orange, errors red; Raul's amber only for the brand. High contrast mode; no light theme.
- Rounded blocks instead of lines. A card's header and its rows share the same insets and padding.
- Page actions sit bottom-right in a compact floating bar with equal-height buttons, the primary one rightmost. Headers hold title and status only.
- Show little text. No command lines or "Show command" in the UI. Say "LOD" (tooltip "Render distance"), never "Far view".
- A version is made only when the player saves: after a change a floating bar, "You have unsaved changes", offers "View changes"; the dialog saves the change to the current version or creates a new one ("Create new version…"). Game settings are global: they are kept as a draft until "Save changes" and are not part of a version. Install-option pictures are large and open full size on a click. Deleting a mod names the profiles it leaves and their versions.
- Whole rows are click targets: a click folds a row open or flips its switch; nested buttons keep their own action.
- Enter submits forms and dialogs, Escape cancels. Text fields show only the caret when focused; other controls show one subtle indicator for keyboard focus only.
- Toasts have a fixed width with the close X on the right.
- Check again and "Update all" live only on the System page; elsewhere a badge on the System nav.
- Words: "enabled" and "disabled" (never on and off), "requires", "LOOT sorting rules" (never masterlist), "LOD" (never Far view), and "collection" for what was a mod list.
- The demo shows what `raul` does; `docs/redesign/COMMANDS.md` lists the command behind each screen. Text that comes from a file or a field is shown as plain text, and a key is never shown again after it is saved.
- Location pictures (Side by side): each side picks a profile and a version; filter by world (New Vegas, plus Capital Wasteland when TTW is on), one side-scrolling row with "All N" to expand, search across both worlds; wheel zooms, drag pans.

## Checking the demo

`node demo/test/run.js` walks every flow at 1280x720, fails on console errors or failed checks, and rewrites the screenshots below. The other scripts in `demo/test/` check one area each (insets, keys, action bar, places, profiles, rows, versions, viewports, lists). They need Node and the `playwright` package. `lists.js` checks the collections, the Nexus key, import and export, and the extras; it never compares pictures, and its crops go to `demo/shots/lists/`.

## The flows

### First start: the setup wizard

The toolbox opens on an eight-step wizard: find the game, choose storage, install the engine, add Tale of Two Wastelands, pick a profile, build LOD, done. Choosing the Beautiful collection as the profile adds a Mods step (nine steps), which installs the collection and can be finished later. Each step shows what was found, what went wrong (game not found, wrong folder, low space) and a busy state.

**1. Wizard 1 welcome**

![wizard 1 welcome](screenshots/01-wizard-1-welcome.png)

**2. Wizard 2 game finding**

![wizard 2 game finding](screenshots/02-wizard-2-game-finding.png)

**3. Wizard 2 game found**

![wizard 2 game found](screenshots/03-wizard-2-game-found.png)

**4. Scenario panel**

![scenario panel](screenshots/04-scenario-panel.png)

**5. Wizard 2 game notfound**

![wizard 2 game notfound](screenshots/05-wizard-2-game-notfound.png)

**6. Wizard 2 game wrongfolder**

![wizard 2 game wrongfolder](screenshots/06-wizard-2-game-wrongfolder.png)

**7. Wizard 3 storage**

![wizard 3 storage](screenshots/07-wizard-3-storage.png)

**8. Wizard 3 storage low**

![wizard 3 storage low](screenshots/08-wizard-3-storage-low.png)

**9. Wizard 4 engine**

![wizard 4 engine](screenshots/09-wizard-4-engine.png)

**10. Wizard 4 engine installing**

![wizard 4 engine installing](screenshots/10-wizard-4-engine-installing.png)

**11. Wizard 5 ttw**

![wizard 5 ttw](screenshots/11-wizard-5-ttw.png)

**12. Wizard 5 ttw installing**

![wizard 5 ttw installing](screenshots/12-wizard-5-ttw-installing.png)

**13. Wizard 5 ttw added**

![wizard 5 ttw added](screenshots/13-wizard-5-ttw-added.png)

**14. Wizard 6 profile**

![wizard 6 profile](screenshots/14-wizard-6-profile.png)

**15. Wizard 7 farview**

![wizard 7 farview](screenshots/15-wizard-7-farview.png)

**16. Wizard 7 farview building**

![wizard 7 farview building](screenshots/16-wizard-7-farview-building.png)

**17. Wizard 8 done**

![wizard 8 done](screenshots/17-wizard-8-done.png)

### Home and playing

Home is one column: a short setup list (New Vegas OK, TTW Installed, Mods OK, Load order OK, LOD OK; storage and engine rows only when they need attention), the live profile, one playtime total and Last played. Play always rechecks the setup first. The stability banner shows here when the setup is untested.

**18. Home after setup**

![home after setup](screenshots/18-home-after-setup.png)

**19. Profile menu**

![profile menu](screenshots/19-profile-menu.png)

**20. Home beautiful**

![home beautiful](screenshots/20-home-beautiful.png)

**21. Play checking**

![play checking](screenshots/21-play-checking.png)

**22. Play result beautiful**

![play result beautiful](screenshots/22-play-result-beautiful.png)

**23. Play running**

![play running](screenshots/23-play-running.png)

**24. Home after play**

![home after play](screenshots/24-home-after-play.png)

**25. Play failed**

![play failed](screenshots/25-play-failed.png)

### LOD (render distance)

Build, rebuild after changes, quality presets, the LOD settings page and details. A built LOD is reused: it remembers the mods, order, quality and settings it was built from, and Installed shows it as the generated LOD group.

**26. Far never**

![far never](screenshots/26-far-never.png)

**27. Far building**

![far building](screenshots/27-far-building.png)

**28. Far done**

![far done](screenshots/28-far-done.png)

**29. Far stale quality**

![far stale quality](screenshots/29-far-stale-quality.png)

**30. Far finetune**

![far finetune](screenshots/30-far-finetune.png)

**31. Far details**

![far details](screenshots/31-far-details.png)

### Installed

Installed has no tabs. It holds the shared mod library with custom groups that fold and drag, rows that fold open on click, the built-in engine group (Built in or In progress, with links), the Tale of Two Wastelands group, install with options and review, and remove with confirm. Benchmarks, stability tests, versions and collections are pages of their own.

**32. Mods list**

![mods list](screenshots/32-mods-list.png)

**33. Mods builtin**

![mods builtin](screenshots/33-mods-builtin.png)

**34. Mods row open**

![mods row open](screenshots/34-mods-row-open.png)

**35. Mods untested card**

![mods untested card](screenshots/35-mods-untested-card.png)

**36. Mods search**

![mods search](screenshots/36-mods-search.png)

**37. Mods group menu**

![mods group menu](screenshots/37-mods-group-menu.png)

**38. Mods new group**

![mods new group](screenshots/38-mods-new-group.png)

**39. Mods drag**

![mods drag](screenshots/39-mods-drag.png)

**40. Mods after drag**

![mods after drag](screenshots/40-mods-after-drag.png)

**41. Install pick**

![install pick](screenshots/41-install-pick.png)

**42. Install options 1**

![install options 1](screenshots/42-install-options-1.png)

**43. Install options 2**

![install options 2](screenshots/43-install-options-2.png)

**44. Install review**

![install review](screenshots/44-install-review.png)

**45. Install busy**

![install busy](screenshots/45-install-busy.png)

**46. Install done**

![install done](screenshots/46-install-done.png)

**47. Install broken**

![install broken](screenshots/47-install-broken.png)

**48. Mods remove confirm**

![mods remove confirm](screenshots/48-mods-remove-confirm.png)

### Benchmarks, stability tests and side by side

Three pages of their own: Stability tests (PLAY) with the run, the known stable setups and a filtered log of warnings and errors; Benchmarks (PLAY) with the run and a history chart; and Side by side (MODS) with location pictures, zoom and pan, where each side picks a profile and a version. A stability test is recommended whenever the exact mod set and order has not passed before; the banner on Installed, Load order, Versions and Home says so.

**49. Test tab**

![test tab](screenshots/49-test-tab.png)

**50. Test stability running**

![test stability running](screenshots/50-test-stability-running.png)

**51. Test stability passed**

![test stability passed](screenshots/51-test-stability-passed.png)

**52. Test bench running**

![test bench running](screenshots/52-test-bench-running.png)

**53. Test bench done**

![test bench done](screenshots/53-test-bench-done.png)

**54. Test pictures zoom**

![test pictures zoom](screenshots/54-test-pictures-zoom.png)

**55. Test log**

![test log](screenshots/55-test-log.png)

**56. Test stability crashed**

![test stability crashed](screenshots/56-test-stability-crashed.png)

### Profiles and load order

Profiles share installed mods and groups; each has its own enabled set, order, LOD, test history, versions, pictures and benchmarks. Game settings are one set for every profile. The profile switcher and Play are in the top bar only. Load order sorts with a preview and flags missing masters, also on Home and in sidebar badges.

**57. Mods hardcore shared library**

![mods hardcore shared library](screenshots/57-mods-hardcore-shared-library.png)

**58. Load hardcore**

![load hardcore](screenshots/58-load-hardcore.png)

**59. Load sort preview**

![load sort preview](screenshots/59-load-sort-preview.png)

**60. Load sorted**

![load sorted](screenshots/60-load-sorted.png)

**61. Load missing master**

![load missing master](screenshots/61-load-missing-master.png)

**62. Home missing master**

![home missing master](screenshots/62-home-missing-master.png)

**63. Profile duplicate**

![profile duplicate](screenshots/63-profile-duplicate.png)

**64. Mods empty profile**

![mods empty profile](screenshots/64-mods-empty-profile.png)

**65. Mods ttw not added**

![mods ttw not added](screenshots/65-mods-ttw-not-added.png)

### Tale of Two Wastelands

TTW is a mod: added from Installed in four steps (from the TTW group, Home or Settings), with a TTW installer file row with Browse and Find in step 2, and it can be enabled or disabled per profile.

**66. Ttw 1 notfound**

![ttw 1 notfound](screenshots/66-ttw-1-notfound.png)

**67. Ttw 1 found**

![ttw 1 found](screenshots/67-ttw-1-found.png)

**68. Ttw 2**

![ttw 2](screenshots/68-ttw-2.png)

**69. Ttw 3**

![ttw 3](screenshots/69-ttw-3.png)

**70. Ttw 3 installing**

![ttw 3 installing](screenshots/70-ttw-3-installing.png)

**71. Ttw 4 done**

![ttw 4 done](screenshots/71-ttw-4-done.png)

### System

Checks for updates on open. The section "Toolbox and engine" has two rows: Raul's Toolbox, with its own update button and the versions and changes of the Toolbox, and Engine, with its own update and Go back (ADR-0026). "Update all" in the header runs the updates that are available, and "Check again" sits beside it when nothing is. Engine builds are listed with "Use this build…" and "Remove…". LOOT sorting rules have their own section with an update button.

**72. System checking**

![system checking](screenshots/72-system-checking.png)

**73. System**

![system](screenshots/73-system.png)

**74. System changes**

![system changes](screenshots/74-system-changes.png)

**75. System update failed**

![system update failed](screenshots/75-system-update-failed.png)

**76. System updating**

![system updating](screenshots/76-system-updating.png)

**77. System updated**

![system updated](screenshots/77-system-updated.png)

**78. System engines**

![system engines](screenshots/78-system-engines.png)

### Doctor, settings and the rest

Doctor checks, settings, high contrast, command palette, shortcuts, reset to the wizard, a skipped-setup home and reduced motion.

**79. Doctor not run**

![doctor not run](screenshots/79-doctor-not-run.png)

**80. Doctor running**

![doctor running](screenshots/80-doctor-running.png)

**81. Doctor results**

![doctor results](screenshots/81-doctor-results.png)

**82. Settings**

![settings](screenshots/82-settings.png)

**83. Settings storage profile**

![settings storage profile](screenshots/83-settings-storage-profile.png)

**84. Settings high contrast**

![settings high contrast](screenshots/84-settings-high-contrast.png)

**85. Palette**

![palette](screenshots/85-palette.png)

**86. Shortcuts**

![shortcuts](screenshots/86-shortcuts.png)

**87. Reset to wizard**

![reset to wizard](screenshots/87-reset-to-wizard.png)

**88. Home skipped ttw later far**

![home skipped ttw later far](screenshots/88-home-skipped-ttw-later-far.png)

**89. Far building reduced motion**

![far building reduced motion](screenshots/89-far-building-reduced-motion.png)

### Collections

Collections is a page of its own under MODS. It shows the bundled Beautiful collection, the collections from Nexus and My collections, and the plan of one collection against your profile: what you have, what you can install from your downloads, what you still have to get and where, and what the collection disables. `Add from Nexus…`, `Import collection…` and `Export profile…` are on the page, and `Enable all for <profile>` enables a collection's mods for the current profile. A collection of 332 mods stays usable: groups fold, search and filters count, and long groups show 40 rows at a time. The confirmation says what changes (mods are added in list order, nothing is removed, plugins are sorted afterwards). The install shows its stage, `n of N`, the mod now installing and the minutes left, and the player can leave and come back. Mods whose installer asks questions wait, then the install options dialog asks them one after another with `n more mods after this`. Downloads by hand: `Open page`, `Waiting for the file`, `Found the file`, and a wrong file refused with its reason. A stopped run resumes; errors say what to do. The profile step of setup offers `Empty`, `Beautiful list` and `Import a collection` on cards of the same size.

**90. Wizard 6 profile with lists**

![wizard 6 profile with lists](screenshots/90-wizard-6-profile-with-lists.png)

**91. Mod lists choose**

![mod lists choose](screenshots/91-mod-lists-choose.png)

**92. Mod list plan**

![mod list plan](screenshots/92-mod-list-plan.png)

**93. Mod list plan to download**

![mod list plan to download](screenshots/93-mod-list-plan-to-download.png)

**94. Mod list needs ttw**

![mod list needs ttw](screenshots/94-mod-list-needs-ttw.png)

**95. Mod list install confirm**

![mod list install confirm](screenshots/95-mod-list-install-confirm.png)

**96. Mod list installing**

![mod list installing](screenshots/96-mod-list-installing.png)

**97. Mod list done**

![mod list done](screenshots/97-mod-list-done.png)

**98. Mod list questions**

![mod list questions](screenshots/98-mod-list-questions.png)

**99. Mod list waiting for file**

![mod list waiting for file](screenshots/99-mod-list-waiting-for-file.png)

**100. Mod list wrong file**

![mod list wrong file](screenshots/100-mod-list-wrong-file.png)

**101. Mod list stopped**

![mod list stopped](screenshots/101-mod-list-stopped.png)

**102. Mod list error disk**

![mod list error disk](screenshots/102-mod-list-error-disk.png)

**103. Mod list failed mod**

![mod list failed mod](screenshots/103-mod-list-failed-mod.png)

**104. Mod list instance in use**

![mod list instance in use](screenshots/104-mod-list-instance-in-use.png)

### The Nexus key and automatic downloads

Settings > `Nexus Mods` keeps the key. The field is masked, a saved key shows only dots and is never shown again, and the check says whether the account is Premium or Free, or that Nexus refused the key, or that there was no connection (the key is kept). It says where the key is kept: the system keyring, a private file when there is no keyring, or the `NEXUS_API_KEY` setting, which cannot be changed here. A short prompt on a collection that needs the key opens the same dialog. With Premium the Toolbox can download for you: the queue, speed, size, time left, pause, and what happens when a file is damaged, when Nexus's request limit is reached, and when Premium ends or the key is removed during a run. **Automatic downloads are planned, not in `raul` yet (#685).** A Free account has one path: open the page, download by hand, and the Toolbox picks the file up. Nexus allows personal keys for personal use; a public release needs an app registration or written permission (#692), and the demo has no registration or sign-in flow.

**105. Nexus no key**

![nexus no key](screenshots/105-nexus-no-key.png)

**106. Nexus premium**

![nexus premium](screenshots/106-nexus-premium.png)

**107. Nexus free**

![nexus free](screenshots/107-nexus-free.png)

**108. Nexus refused**

![nexus refused](screenshots/108-nexus-refused.png)

**109. Nexus offline**

![nexus offline](screenshots/109-nexus-offline.png)

**110. Nexus private file**

![nexus private file](screenshots/110-nexus-private-file.png)

**111. Nexus environment**

![nexus environment](screenshots/111-nexus-environment.png)

**112. Nexus remove confirm**

![nexus remove confirm](screenshots/112-nexus-remove-confirm.png)

**113. Mod list key prompt**

![mod list key prompt](screenshots/113-mod-list-key-prompt.png)

**114. Mod list download running**

![mod list download running](screenshots/114-mod-list-download-running.png)

**115. Mod list download damaged**

![mod list download damaged](screenshots/115-mod-list-download-damaged.png)

**116. Mod list download limit**

![mod list download limit](screenshots/116-mod-list-download-limit.png)

**117. Mod list download premium ended**

![mod list download premium ended](screenshots/117-mod-list-download-premium-ended.png)

### Import and export of collections

`Import collection…` takes a TOML file by picking, Browse or drop, checks it, and shows a preview before anything changes. Then `Install now…` or `Keep in My collections`. Errors are plain: not a TOML file (the line), another format, another game, an empty file, a file that is too big, and broken rules, all of them listed with their mods. A list with the same name can replace the old one or be kept beside it. Text from the file is always shown as plain text. `Export profile…` writes the profile as a collection: what goes in, what stays out, and the mods without a Nexus id that become `by hand`. **Keeping imported collections ("My collections") is planned, not in `raul` yet: `raul modlist` takes a path to a file.**

**118. Import pick**

![import pick](screenshots/118-import-pick.png)

**119. Import preview**

![import preview](screenshots/119-import-preview.png)

**120. Import duplicate**

![import duplicate](screenshots/120-import-duplicate.png)

**121. Import error not toml**

![import error not toml](screenshots/121-import-error-not-toml.png)

**122. Import error schema**

![import error schema](screenshots/122-import-error-schema.png)

**123. Import error game**

![import error game](screenshots/123-import-error-game.png)

**124. Import error rules**

![import error rules](screenshots/124-import-error-rules.png)

**125. Import error empty**

![import error empty](screenshots/125-import-error-empty.png)

**126. Import error big**

![import error big](screenshots/126-import-error-big.png)

**127. Import html name**

![import html name](screenshots/127-import-html-name.png)

**128. Import needs ttw**

![import needs ttw](screenshots/128-import-needs-ttw.png)

**129. Mod lists my lists**

![mod lists my lists](screenshots/129-mod-lists-my-lists.png)

**130. Mod list empty**

![mod list empty](screenshots/130-mod-list-empty.png)

**131. Export form**

![export form](screenshots/131-export-form.png)

**132. Export done**

![export done](screenshots/132-export-done.png)

### Other things raul does

`Made by raul` add-ons that stay off when switched off and are not added back when removed; the file conflicts of a mod in its details; the window mode with the other display settings on Game settings; and the bug report. The TTW file can be found in, or waited for in, the Downloads folder. `docs/redesign/COMMANDS.md` lists every command and the demo screen that shows it.

**133. Addon made by raul**

![addon made by raul](screenshots/133-addon-made-by-raul.png)

**134. Mod conflicts**

![mod conflicts](screenshots/134-mod-conflicts.png)

**135. Settings window mode**

![settings window mode](screenshots/135-settings-window-mode.png)

**136. Bug report**

![bug report](screenshots/136-bug-report.png)

**137. Ttw watch**

![ttw watch](screenshots/137-ttw-watch.png)

Also: the install options have a large picture that opens full size on a click, a change is saved as a version only when the player says so, deleting a mod names the profiles, a plugin can be locked for Sort, and the LOD settings and System page got Undo last change and Go back (`raul lod settings undo`, `raul update rollback`).

**138. Install options picture**

![install options picture](screenshots/138-install-options-picture.png)

**139. Install options picture full**

![install options picture full](screenshots/139-install-options-picture-full.png)

**140. Version bar**

![version bar](screenshots/140-version-bar.png)

**141. Version save dialog**

![version save dialog](screenshots/141-version-save-dialog.png)

**142. Mod delete profiles**

![mod delete profiles](screenshots/142-mod-delete-profiles.png)

**143. Plugin locked**

![plugin locked](screenshots/143-plugin-locked.png)

Installed shows the LOD that raul made as a group (`raul lod mods`), and the setup's profile step can import a Mod Organizer 2 profile (`raul setup --import-mo2`).

**144. Mods generated lod**

![mods generated lod](screenshots/144-mods-generated-lod.png)

**145. Mods generated lod stale**

![mods generated lod stale](screenshots/145-mods-generated-lod-stale.png)

**146. Mods generated lod off**

![mods generated lod off](screenshots/146-mods-generated-lod-off.png)

**147. Wizard 6 mo2 link**

![wizard 6 mo2 link](screenshots/147-wizard-6-mo2-link.png)

**148. Mo2 pick**

![mo2 pick](screenshots/148-mo2-pick.png)

**149. Mo2 importing**

![mo2 importing](screenshots/149-mo2-importing.png)

**150. Mo2 done**

![mo2 done](screenshots/150-mo2-done.png)

**151. Mo2 disagree**

![mo2 disagree](screenshots/151-mo2-disagree.png)

**152. Mo2 error**

![mo2 error](screenshots/152-mo2-error.png)

**153. Mo2 failed**

![mo2 failed](screenshots/153-mo2-failed.png)

**154. Wizard 6 mo2 imported**

![wizard 6 mo2 imported](screenshots/154-wizard-6-mo2-imported.png)

LOD settings has a folded Advanced settings card with its warning and the one-time lock (the per-level terrain settings and the git folder switch), and Undo restore brings back what the last Restore defaults changed (`raul lod settings undo`).

**155. Lod settings advanced locked**

![lod settings advanced locked](screenshots/155-lod-settings-advanced-locked.png)

**156. Lod settings advanced open**

![lod settings advanced open](screenshots/156-lod-settings-advanced-open.png)

**157. Lod settings restore confirm**

![lod settings restore confirm](screenshots/157-lod-settings-restore-confirm.png)

**158. Lod settings undo restore**

![lod settings undo restore](screenshots/158-lod-settings-undo-restore.png)

**159. Mod list plan counts**

![mod list plan counts](screenshots/159-mod-list-plan-counts.png)

System shows every part's version and how it updates, the Engine updates on its own with Go back, and Settings has the engine channel (ADR-0026).

**160. System parts versions**

![system parts versions](screenshots/160-system-parts-versions.png)

**161. System engine updating**

![system engine updating](screenshots/161-system-engine-updating.png)

**162. System engine updated**

![system engine updated](screenshots/162-system-engine-updated.png)

**163. Settings engine channel**

![settings engine channel](screenshots/163-settings-engine-channel.png)

**164. System engine rolling**

![system engine rolling](screenshots/164-system-engine-rolling.png)
