<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Raul's Toolbox: the design standard

The clickable Vue demo in [`demo-vue/`](demo-vue) (Vue 3 and TypeScript, built with Vite into one self-contained `index.html`) is the **golden standard for all design work on Raul's Toolbox**. The GUI is built to look and behave like it: layout, colours, wording, flows and keyboard handling. Where the app and the demo differ, the demo wins unless a later decision in this folder says otherwise. Change the design by changing the demo first (its components are in [`demo-vue/src/ui/`](demo-vue/src/ui), its pages in [`demo-vue/src/pages/`](demo-vue/src/pages)), then the app. The older plain-JS demo in [`demo/`](demo) is outdated and no longer a standard: it stays only until nothing reads it (the Vue demo still inlines its state and actions from `demo/src/`).

Build the Vue demo (`pnpm install --frozen-lockfile && pnpm exec vite build` in `demo-vue/`, or `pnpm dev`) and open `demo-vue/dist/index.html` in a browser; the public site shows the same build at `/demo/`. It starts with the setup wizard and keeps its state in the browser, like a first start of the real app. Everything is clickable; data is mocked.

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

`pnpm verify` in `demo-vue/` runs the lint, the style rules, the component checks, the types and the three builds (the demo, the component gallery and the judge page). CI runs it as the `design-demo` job.

The public site's guided tour ([`site/tour.js`](../../site/tour.js), at `/tour/`) drives this demo. It reads the demo's state through one read-only hook, `window.__raulTour.snapshot()` ([`demo-vue/src/tour.ts`](demo-vue/src/tour.ts)), and highlights what it points at by `data-tour` attributes, never by styling classes: keep a `data-tour` when restyling or moving a component, and add one to a new control a tour step names. `site/check.js` walks the whole tour in a browser against the built demo.

The scripts below belong to the older demo and still run against it:

`node demo/test/run.js` walks every flow at 1280x720, fails on console errors or failed checks, and rewrites the screenshots below. The other scripts in `demo/test/` check one area each (insets, keys, action bar, locations, profiles, rows, versions, viewports, lists). They need Node and the `playwright` package. `lists.js` checks the collections, the Nexus key, import and export, and the extras; it never compares pictures, and its crops go to `demo/shots/lists/`.

## Porting a page to the egui components

The app's components in `crates/raul-gui/src/ui/` are the demo's `Ui*.vue` components, one to one. The window around the pages is already built from them: `crates/raul-gui/src/shell/frame.rs` draws the demo's `App.vue` grid (top bar, sidebar, page container, footer) and is the pattern a page port follows.

- **Data in, events out.** A component, and anything built from components, takes plain view data and returns what the person did. `frame::show` takes a `ShellView` (the profile, Play, the sidebar's groups with their dots and spinners, the footer line) and returns `FrameEvents` (a page pressed, Back, Search, Play, the profile chip). It keeps no state and runs no command. The owner (`shell::App` for the frame, the page for its body) builds the view data from what it knows and acts on the events. A pure function from the app's state to the view data (`nav::nav_groups`, `nav::nav_dot`, `play::play_button`) is tested on its own, without drawing.
- **The page sits in the frame's slots.** The frame asks a page for its bar, its body and what floats over the page area (`frame::PageSlots`). It draws them in the demo's `UiPage`, inside the page area's padding (`--pad` above, the `--gut` gutter at the sides; `frame::gutter`).
- **An old page runs inside an adapter until it is ported.** `shell/legacy_page.rs` puts an old page's header (and pinned step bar) in the bar slot, its body in the body slot, and its action bar and the unsaved-changes bar over the area. Porting a page means: build its bar and body from `ui::*` with its own view data and events, give it its own `PageSlots`, delete its old drawing code and the parts of `widgets.rs`, `layout.rs` and `theme.rs` that only it used, and move its tests to the components' behaviour and accessibility (no pictures or pixels).
- **A page of a controller with jobs draws from a snapshot.** A page that owns a controller (the Collections page: jobs, folds, dialogs) implements `Page::frame` instead of `Page::ui`, and `shell/legacy_page.rs` hands the frame to it. Each frame the page first runs its non-drawing step (reads job answers, follows the Profile, ticks clocks), then builds an owned `Snapshot` (pure functions of its state, tested without drawing), draws it through a `PageSlots` implementation, and applies the list of `Act`s the slots collected. The slots hold `&Snapshot` and a `RefCell<Vec<Act>>`: closures of different slots all push onto it, which a `&mut` would not allow. The few things a component edits in place (a search text, a typed field) are `&mut` fields of the page's view state next to the snapshot, not in it.
- **Lists of rows can be shared with another page.** The Collections plan rows and their filter bar are also the Setup wizard's Mods step; they live in one file (`mod_lists/rows.rs`) and take view data only, so a second page uses them without a copy.
- **Test by role.** A row's name is said by its button, by its text, and by status icons, so `query_by_label("Alpha")` finds several nodes: query by role and label (`mod_row`). Tabs are `Role::Tab`. Text that sits behind a notice's Details link is in a dialog until it is opened. Buttons are clicked where the page puts them, so a state that adds more end buttons than a row has room for shows as a button outside the window: check the rects, and give the extra buttons a place (the open row's details).
- **Keep the page's own `over` for what floats.** The unsaved-changes bar and the page's dialogs go in the `over` slot, in that order.
- **One concern per file.** The shell is split the same way a page should be: the seam (`frame.rs`), the pure view data (`nav.rs`, `play.rs`, `status.rs`, `history.rs`), and the window's other duties in their own files (`profiles.rs`, `toasts.rs`, `palette.rs`, `quit.rs`, `watch.rs`, `versions_changes.rs`).
- **Every page has its gallery entry.** The gallery (`cargo run --example ui_gallery`, a developer tool that the app does not ship) has a "Shell and pages" section beside the components: the new shell around each page fixture, without an Instance or a game, to look at next to the Vue demo. Its entries come from `pages::fixtures()`, the states the page tests already run, so a page's entry is its fixtures and nothing is copied. A ported page gives fixtures for at least its empty state, a filled state, a job running and an error, and the page is not done until those entries show it inside the new shell. `tests/gallery.rs` checks that every fixture has its entry and draws the shell around it.
- **Where the app differs from the demo, write it down.** The app keeps what the demo lacks and leaves out what only the demo needs; each such case is named in the code that keeps it (for the frame: the window's own title bar instead of `UiWindow`'s, the narrow-window page bar below 860 points, the status line in the footer, the brand that leaves setup).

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

**15. Wizard 7 lod**

![wizard 7 lod](screenshots/15-wizard-7-lod.png)

**16. Wizard 7 lod building**

![wizard 7 lod building](screenshots/16-wizard-7-lod-building.png)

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

**22. Play result hardcore**

![play result hardcore](screenshots/22-play-result-hardcore.png)

**23. Play running**

![play running](screenshots/23-play-running.png)

**24. Home after play**

![home after play](screenshots/24-home-after-play.png)

**25. Play failed**

![play failed](screenshots/25-play-failed.png)

### LOD (render distance)

Build, rebuild after changes, quality presets and details. The LOD page has four tabs: Build, Settings, Plugins and History. A built LOD is reused: it remembers the mods, order, quality and settings it was built from, and Installed shows it as the generated LOD group.

**26. Lod never**

![lod never](screenshots/26-lod-never.png)

**27. Lod building**

![lod building](screenshots/27-lod-building.png)

**28. Lod done**

![lod done](screenshots/28-lod-done.png)

**29. Lod stale quality**

![lod stale quality](screenshots/29-lod-stale-quality.png)

**30. Lod finetune**

![lod finetune](screenshots/30-lod-finetune.png)

**31. Lod details**

![lod details](screenshots/31-lod-details.png)

### Installed

Installed has no tabs. It holds the shared mod library with custom groups that fold and drag, rows that fold open on click, the built-in engine group (Built in or In progress, with links), the Tale of Two Wastelands group, install with options and review, and remove with confirm. Benchmarks, stability tests, versions and collections are pages of their own.

**32. Installed list**

![installed list](screenshots/32-installed-list.png)

**33. Installed builtin**

![installed builtin](screenshots/33-installed-builtin.png)

**34. Installed row open**

![installed row open](screenshots/34-installed-row-open.png)

**35. Installed changes bar**

![installed changes bar](screenshots/35-installed-changes-bar.png)

**36. Installed search**

![installed search](screenshots/36-installed-search.png)

**37. Installed disabled filter**

![installed disabled filter](screenshots/37-installed-disabled-filter.png)

**38. Installed group menu**

![installed group menu](screenshots/38-installed-group-menu.png)

**39. Installed new group**

![installed new group](screenshots/39-installed-new-group.png)

**40. Installed drag**

![installed drag](screenshots/40-installed-drag.png)

**41. Installed after drag**

![installed after drag](screenshots/41-installed-after-drag.png)

**42. Install pick**

![install pick](screenshots/42-install-pick.png)

**43. Install options 1**

![install options 1](screenshots/43-install-options-1.png)

**44. Install options 2**

![install options 2](screenshots/44-install-options-2.png)

**45. Install review**

![install review](screenshots/45-install-review.png)

**46. Install busy**

![install busy](screenshots/46-install-busy.png)

**47. Install done**

![install done](screenshots/47-install-done.png)

**48. Install broken**

![install broken](screenshots/48-install-broken.png)

**49. Installed remove confirm**

![installed remove confirm](screenshots/49-installed-remove-confirm.png)

### Stability tests, benchmarks and side by side

**50. Stability page**

![stability page](screenshots/50-stability-page.png)

**51. Stability running**

![stability running](screenshots/51-stability-running.png)

**52. Stability passed**

![stability passed](screenshots/52-stability-passed.png)

**53. Benchmarks page**

![benchmarks page](screenshots/53-benchmarks-page.png)

**54. Benchmark running**

![benchmark running](screenshots/54-benchmark-running.png)

**55. Benchmark done**

![benchmark done](screenshots/55-benchmark-done.png)

**56. Side by side**

![side by side](screenshots/56-side-by-side.png)

**57. Side by side version menu**

![side by side version menu](screenshots/57-side-by-side-version-menu.png)

**58. Side by side zoom**

![side by side zoom](screenshots/58-side-by-side-zoom.png)

**59. Stability log**

![stability log](screenshots/59-stability-log.png)

**60. Stability crashed**

![stability crashed](screenshots/60-stability-crashed.png)

### Profiles and load order

Profiles share installed mods and groups; each has its own enabled set, order, LOD, test history, versions, pictures and benchmarks. Game settings are one set for every profile. The profile switcher and Play are in the top bar only. Load order sorts with a preview and flags missing masters, also on Home and in sidebar badges.

**61. Installed hardcore shared library**

![installed hardcore shared library](screenshots/61-installed-hardcore-shared-library.png)

**62. Load hardcore**

![load hardcore](screenshots/62-load-hardcore.png)

**63. Load sort preview**

![load sort preview](screenshots/63-load-sort-preview.png)

**64. Load sorted**

![load sorted](screenshots/64-load-sorted.png)

**65. Load missing master**

![load missing master](screenshots/65-load-missing-master.png)

**66. Home missing master**

![home missing master](screenshots/66-home-missing-master.png)

**67. Profile duplicate**

![profile duplicate](screenshots/67-profile-duplicate.png)

**68. Profile delete confirm**

![profile delete confirm](screenshots/68-profile-delete-confirm.png)

**69. Installed empty profile**

![installed empty profile](screenshots/69-installed-empty-profile.png)

### Tale of Two Wastelands

TTW is a mod: added from Installed in four steps (from the TTW group, Home or Settings), with a TTW installer file row with Browse and Find in step 2, and it can be enabled or disabled per profile.

**70. Installed ttw not added**

![installed ttw not added](screenshots/70-installed-ttw-not-added.png)

**71. Ttw 1 notfound**

![ttw 1 notfound](screenshots/71-ttw-1-notfound.png)

**72. Ttw 1 found**

![ttw 1 found](screenshots/72-ttw-1-found.png)

**73. Ttw 2**

![ttw 2](screenshots/73-ttw-2.png)

**74. Ttw 3**

![ttw 3](screenshots/74-ttw-3.png)

**75. Ttw 3 installing**

![ttw 3 installing](screenshots/75-ttw-3-installing.png)

**76. Ttw 4 done**

![ttw 4 done](screenshots/76-ttw-4-done.png)

### System

Checks for updates on open. The section "Toolbox and engine" has two rows: Raul's Toolbox, with its own update button and the versions and changes of the Toolbox, and Engine, with its own update and Go back (ADR-0026). "Update all" in the header runs the updates that are available, and "Check again" sits beside it when nothing is. Engine builds are listed with "Use this build…" and "Remove…". LOOT sorting rules have their own section with an update button.

**77. System checking**

![system checking](screenshots/77-system-checking.png)

**78. System**

![system](screenshots/78-system.png)

**79. System changes**

![system changes](screenshots/79-system-changes.png)

**80. System update failed**

![system update failed](screenshots/80-system-update-failed.png)

**81. System updating**

![system updating](screenshots/81-system-updating.png)

**82. System updated**

![system updated](screenshots/82-system-updated.png)

**83. System engines**

![system engines](screenshots/83-system-engines.png)

### Doctor, settings and the rest

Doctor checks, settings, high contrast, command palette, shortcuts, reset to the wizard, a skipped-setup home and reduced motion.

**84. Doctor not run**

![doctor not run](screenshots/84-doctor-not-run.png)

**85. Doctor running**

![doctor running](screenshots/85-doctor-running.png)

**86. Doctor results**

![doctor results](screenshots/86-doctor-results.png)

**87. Settings**

![settings](screenshots/87-settings.png)

**88. Settings storage nexus**

![settings storage nexus](screenshots/88-settings-storage-nexus.png)

**89. Settings high contrast**

![settings high contrast](screenshots/89-settings-high-contrast.png)

**90. Palette**

![palette](screenshots/90-palette.png)

**91. Shortcuts**

![shortcuts](screenshots/91-shortcuts.png)

**92. Reset to wizard**

![reset to wizard](screenshots/92-reset-to-wizard.png)

**93. Home skipped ttw later lod**

![home skipped ttw later lod](screenshots/93-home-skipped-ttw-later-lod.png)

**94. Lod building reduced motion**

![lod building reduced motion](screenshots/94-lod-building-reduced-motion.png)

### Collections

Collections is a page of its own under MODS. It shows the bundled Beautiful collection, the collections from Nexus and My collections, and the plan of one collection against your profile: what you have, what you can install from your downloads, what you still have to get and where, and what the collection disables. `Add from Nexus…`, `Import collection…` and `Export profile…` are on the page, and `Enable all for <profile>` enables a collection's mods for the current profile. A collection of 332 mods stays usable: groups fold, search and filters count, and long groups show 40 rows at a time. The confirmation says what changes (mods are added in list order, nothing is removed, plugins are sorted afterwards). The install shows its stage, `n of N`, the mod now installing and the minutes left, and the player can leave and come back. Mods whose installer asks questions wait, then the install options dialog asks them one after another with `n more mods after this`. Downloads by hand: `Open page`, `Waiting for the file`, `Found the file`, and a wrong file refused with its reason. A stopped run resumes; errors say what to do. The profile step of setup offers `Empty`, `Beautiful list` and `Import a collection` on cards of the same size.

**95. Wizard 6 profile with lists**

![wizard 6 profile with lists](screenshots/95-wizard-6-profile-with-lists.png)

**96. Collection needs ttw**

![collection needs ttw](screenshots/96-collection-needs-ttw.png)

**97. Collections choose**

![collections choose](screenshots/97-collections-choose.png)

**98. Collection plan**

![collection plan](screenshots/98-collection-plan.png)

**99. Collection plan to download**

![collection plan to download](screenshots/99-collection-plan-to-download.png)

**100. Collection install confirm**

![collection install confirm](screenshots/100-collection-install-confirm.png)

**101. Collection installing**

![collection installing](screenshots/101-collection-installing.png)

**102. Collection done**

![collection done](screenshots/102-collection-done.png)

**103. Collection questions**

![collection questions](screenshots/103-collection-questions.png)

**104. Collection waiting for file**

![collection waiting for file](screenshots/104-collection-waiting-for-file.png)

**105. Collection wrong file**

![collection wrong file](screenshots/105-collection-wrong-file.png)

**106. Collection stopped**

![collection stopped](screenshots/106-collection-stopped.png)

**107. Collection error disk**

![collection error disk](screenshots/107-collection-error-disk.png)

**108. Collection failed mod**

![collection failed mod](screenshots/108-collection-failed-mod.png)

**109. Collection instance in use**

![collection instance in use](screenshots/109-collection-instance-in-use.png)

### The Nexus key and automatic downloads

Settings > `Nexus Mods` keeps the key. The field is masked, a saved key shows only dots and is never shown again, and the check says whether the account is Premium or Free, or that Nexus refused the key, or that there was no connection (the key is kept). It says where the key is kept: the system keyring, a private file when there is no keyring, or the `NEXUS_API_KEY` setting, which cannot be changed here. A short prompt on a collection that needs the key opens the same dialog. With Premium the Toolbox can download for you: the queue, speed, size, time left, pause, and what happens when a file is damaged, when Nexus's request limit is reached, and when Premium ends or the key is removed during a run. **Automatic downloads are planned, not in `raul` yet (#685).** A Free account has one path: open the page, download by hand, and the Toolbox picks the file up. Nexus allows personal keys for personal use; a public release needs an app registration or written permission (#692), and the demo has no registration or sign-in flow.

**110. Nexus no key**

![nexus no key](screenshots/110-nexus-no-key.png)

**111. Nexus premium**

![nexus premium](screenshots/111-nexus-premium.png)

**112. Nexus remove confirm**

![nexus remove confirm](screenshots/112-nexus-remove-confirm.png)

**113. Nexus free**

![nexus free](screenshots/113-nexus-free.png)

**114. Nexus refused**

![nexus refused](screenshots/114-nexus-refused.png)

**115. Nexus offline**

![nexus offline](screenshots/115-nexus-offline.png)

**116. Nexus private file**

![nexus private file](screenshots/116-nexus-private-file.png)

**117. Nexus environment**

![nexus environment](screenshots/117-nexus-environment.png)

**118. Collection key prompt**

![collection key prompt](screenshots/118-collection-key-prompt.png)

**119. Collection download running**

![collection download running](screenshots/119-collection-download-running.png)

**120. Collection download damaged**

![collection download damaged](screenshots/120-collection-download-damaged.png)

**121. Collection download limit**

![collection download limit](screenshots/121-collection-download-limit.png)

**122. Collection download premium ended**

![collection download premium ended](screenshots/122-collection-download-premium-ended.png)

### Import and export of collections

`Import collection…` takes a TOML file by picking, Browse or drop, checks it, and shows a preview before anything changes. Then `Install now…` or `Keep in My collections`. Errors are plain: not a TOML file (the line), another format, another game, an empty file, a file that is too big, and broken rules, all of them listed with their mods. A list with the same name can replace the old one or be kept beside it. Text from the file is always shown as plain text. `Export profile…` writes the profile as a collection: what goes in, what stays out, and the mods without a Nexus id that become `by hand`. **Keeping imported collections ("My collections") is planned, not in `raul` yet: `raul modlist` takes a path to a file.**

**123. Import pick**

![import pick](screenshots/123-import-pick.png)

**124. Import error not toml**

![import error not toml](screenshots/124-import-error-not-toml.png)

**125. Import error schema**

![import error schema](screenshots/125-import-error-schema.png)

**126. Import error game**

![import error game](screenshots/126-import-error-game.png)

**127. Import error rules**

![import error rules](screenshots/127-import-error-rules.png)

**128. Import error empty**

![import error empty](screenshots/128-import-error-empty.png)

**129. Import error big**

![import error big](screenshots/129-import-error-big.png)

**130. Import html name**

![import html name](screenshots/130-import-html-name.png)

**131. Import preview**

![import preview](screenshots/131-import-preview.png)

**132. Import duplicate**

![import duplicate](screenshots/132-import-duplicate.png)

**133. Collections mine**

![collections mine](screenshots/133-collections-mine.png)

**134. Import needs ttw**

![import needs ttw](screenshots/134-import-needs-ttw.png)

**135. Collection empty**

![collection empty](screenshots/135-collection-empty.png)

**136. Export form**

![export form](screenshots/136-export-form.png)

**137. Export done**

![export done](screenshots/137-export-done.png)

### Other things raul does

`Made by raul` add-ons that stay off when switched off and are not added back when removed; the file conflicts of a mod in its details; the window mode with the other display settings on Game settings; and the bug report. The TTW file can be found in, or waited for in, the Downloads folder. `docs/redesign/COMMANDS.md` lists every command and the demo screen that shows it.

**138. Installed addon made by raul**

![installed addon made by raul](screenshots/138-installed-addon-made-by-raul.png)

**139. Installed mod conflicts**

![installed mod conflicts](screenshots/139-installed-mod-conflicts.png)

**140. Game settings options**

![game settings options](screenshots/140-game-settings-options.png)

**141. Game settings option open**

![game settings option open](screenshots/141-game-settings-option-open.png)

**142. Game settings unsaved bar**

![game settings unsaved bar](screenshots/142-game-settings-unsaved-bar.png)

**143. Game settings custom frame cap**

![game settings custom frame cap](screenshots/143-game-settings-custom-frame-cap.png)

**144. Game settings match sensitivity**

![game settings match sensitivity](screenshots/144-game-settings-match-sensitivity.png)

**145. Game settings ini files**

![game settings ini files](screenshots/145-game-settings-ini-files.png)

**146. Game settings edit in ini**

![game settings edit in ini](screenshots/146-game-settings-edit-in-ini.png)

**147. Game settings ini line**

![game settings ini line](screenshots/147-game-settings-ini-line.png)

**148. Bug report**

![bug report](screenshots/148-bug-report.png)

**149. Ttw watch**

![ttw watch](screenshots/149-ttw-watch.png)

**150. Install options picture**

![install options picture](screenshots/150-install-options-picture.png)

**151. Install options picture full**

![install options picture full](screenshots/151-install-options-picture-full.png)

**152. Changes bar**

![changes bar](screenshots/152-changes-bar.png)

**153. Changes dialog**

![changes dialog](screenshots/153-changes-dialog.png)

**154. Create version dialog**

![create version dialog](screenshots/154-create-version-dialog.png)

**155. Mod delete profiles**

![mod delete profiles](screenshots/155-mod-delete-profiles.png)

**156. Load plugin locked**

![load plugin locked](screenshots/156-load-plugin-locked.png)

**157. Installed generated lod**

![installed generated lod](screenshots/157-installed-generated-lod.png)

**158. Installed generated lod stale**

![installed generated lod stale](screenshots/158-installed-generated-lod-stale.png)

**159. Installed generated lod off**

![installed generated lod off](screenshots/159-installed-generated-lod-off.png)

**160. Wizard 6 mo2 link**

![wizard 6 mo2 link](screenshots/160-wizard-6-mo2-link.png)

**161. Mo2 pick**

![mo2 pick](screenshots/161-mo2-pick.png)

**162. Mo2 importing**

![mo2 importing](screenshots/162-mo2-importing.png)

**163. Mo2 done**

![mo2 done](screenshots/163-mo2-done.png)

**164. Wizard 6 mo2 imported**

![wizard 6 mo2 imported](screenshots/164-wizard-6-mo2-imported.png)

**165. Mo2 disagree**

![mo2 disagree](screenshots/165-mo2-disagree.png)

**166. Mo2 error**

![mo2 error](screenshots/166-mo2-error.png)

**167. Mo2 failed**

![mo2 failed](screenshots/167-mo2-failed.png)

**168. LOD Settings tab, advanced locked**

![lod settings advanced locked](screenshots/168-lod-settings-advanced-locked.png)

**169. LOD Settings tab, advanced open**

![lod settings advanced open](screenshots/169-lod-settings-advanced-open.png)

**170. LOD Settings tab, restore confirm**

![lod settings restore confirm](screenshots/170-lod-settings-restore-confirm.png)

**171. LOD Settings tab, undo restore**

![lod settings undo restore](screenshots/171-lod-settings-undo-restore.png)

**172. Collection plan counts**

![collection plan counts](screenshots/172-collection-plan-counts.png)

**173. System parts versions**

![system parts versions](screenshots/173-system-parts-versions.png)

**174. System engine updating**

![system engine updating](screenshots/174-system-engine-updating.png)

**175. System engine updated**

![system engine updated](screenshots/175-system-engine-updated.png)

**176. Settings engine channel**

![settings engine channel](screenshots/176-settings-engine-channel.png)

**177. System engine rolling**

![system engine rolling](screenshots/177-system-engine-rolling.png)

**178. Wizard 7 mods step**

![wizard 7 mods step](screenshots/178-wizard-7-mods-step.png)

**179. Wizard 8 lod after mods later**

![wizard 8 lod after mods later](screenshots/179-wizard-8-lod-after-mods-later.png)

**180. Collection enable from list**

![collection enable from list](screenshots/180-collection-enable-from-list.png)

**181. Collection enable all**

![collection enable all](screenshots/181-collection-enable-all.png)

**182. Add from nexus link**

![add from nexus link](screenshots/182-add-from-nexus-link.png)

**183. Add from nexus check**

![add from nexus check](screenshots/183-add-from-nexus-check.png)

**184. Add from nexus running**

![add from nexus running](screenshots/184-add-from-nexus-running.png)

**185. Add from nexus done**

![add from nexus done](screenshots/185-add-from-nexus-done.png)

**186. Version delete confirm**

![version delete confirm](screenshots/186-version-delete-confirm.png)

**187. System update all**

![system update all](screenshots/187-system-update-all.png)
