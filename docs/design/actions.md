# Where actions live (proposal)

Status: proposal. Nothing here is in the app yet. The clickable demo shows it for Collections (list and detail),
Installed and Versions; add `?old` to the demo address to see the same pages with the floating bars as they are today.

The problem: nearly every action became a floating bar or a snackbar, pages do too much, and a player sees many
modding options at once. The Collections list shows two floating bars together ("You have unsaved changes" and a bar
with Export profile, Add from Nexus and Import collection) plus the same import buttons again in the page body.

## Rules

1. **Page actions** sit in the page header, top right: one primary button, the rest in a "⋯" overflow menu.
2. **Group and table actions** sit in that group's (or table's) header, right-aligned, next to its count.
3. **Row actions** show on hover or focus, or sit in a row "⋯". A row never carries more than one visible button.
4. **Floating bars** are for transient, app-wide state only. At most ONE at a time. The unsaved-changes bar wins.
   A run's progress goes in the page, never in a floating bar.
5. **Toasts** are short confirmations ("Copied", "Installed"). They carry no choice, except Undo.
6. **Progressive disclosure.** Modding options are behind "Advanced" or a detail view by default. A page shows the one or
   two things a player needs; everything else is one click away.
7. **One location per action.** An action that is in the header is not repeated in the body, and not in a bar.

## Audit

Counts of a set are ONE form: the quiet count chip (`cnt`, helper `cntOf(x, y, verb, {warn, err})`) carrying the
full text "X of Y verb" ("12 of 30 downloaded", "8 of 12 enabled"), at the top right of group headers, card headers and
tab rows. Tint: ok when complete, amber when some need attention, red when some failed. No bare numbers for a set.

Buttons counts are the visible buttons beside the content (floating bar plus header and body call-to-actions).

| Page | Does now | Floating bars | Visible buttons | Moves where |
|---|---|---|---|---|
| Home | status rows, Play, "Not tested" card | "unsaved changes" | 3 to 5 | Stays. The untested notice stays one in-page card, no snackbar. |
| Installed | mod list, groups, install, undo | Undo, New group, Install mod, plus "unsaved changes" | 3 + 2 | Header: **Install mod…** primary; "⋯": New group, Undo. Group header: its own rename, move, delete menu (as now). Unsaved bar stays alone. |
| Collections list | bundled, Nexus and own lists, import | Export profile, Add from Nexus, Import collection, plus "unsaved changes"; the same two import buttons again in the empty state | 3 + 2 + 2 | Header: **Import collection…** primary; "⋯": Add from Nexus, Export profile. The empty state only says where to import. |
| Collection detail | header card, banners, run card, tiles, filters, groups, by-hand section, 5 to 8 actions | Cancel or Remove, Open next pages, Look in Downloads, Download, Enable all, Install, plus "unsaved changes" | 6 to 8 + 2 | **Split into tabs**, see below. |
| Versions | saved points, compare, revert | Create version, plus "unsaved changes" | 1 + 2 | Header: **Create version…** primary (no menu needed). |
| Side by side | take pictures, compare | Cancel, Take pictures | 2 | Header: Take pictures primary. A running job is a card in the page, with Cancel in the card. |
| Load order | sort, preview moves | Cancel, Apply N moves | 2 | Apply is the page header primary while a preview is open; Cancel in the preview card. |
| LOD | build, rebuild, settings | Cancel, Build/Rebuild, plus "unsaved changes" | 3 + 2 | Header: Build LOD primary; the settings are the Settings tab. The run is a card in the page. |
| LOD, Settings tab | many tuning controls | Undo restore, Restore defaults | 3 | A tab of the LOD page (Build, Settings, Plugins, History), no page of its own. "⋯": Restore defaults, Undo restore. |
| TTW install | step flow | Cancel or Close, Back, Next | 2 to 3 | A flow, not a page: its own footer (Back, Next), no floating bar. Cancel in the header "⋯". |
| System | engine, updates | Cancel, Check again, Update all | 2 to 3 | Header: Update all primary; "⋯": Check again. |
| Doctor | checks | Cancel, Run all checks | 1 to 2 | Header: Run all checks primary. |
| Stability tests / Benchmarks | runs, results | Test running snack, plus "unsaved changes" | 1 + 2 | Run progress goes into the page. Run is the header primary. |
| Game settings | game .ini options | "Unsaved settings" (Discard, Save) | 2 | Stays: it is the one transient app-wide state of that page. Most options go behind "Advanced". |
| Settings | app options | "unsaved changes" | 2 | No page actions. |
| Setup wizard | steps | step bar (Back, Next) | 2 | Stays: a flow with its own footer. |

Pages that do too much: **Collection detail** (a plan, a run, a by-hand list, filters and eight actions on one page),
**the LOD Settings tab** (every knob at once), **Game settings** (every option at once), **Installed** when a collection is open
in it. Proposed splits:

- Collection detail becomes tabs (below). The LOD Settings tab becomes "Basic" (3 controls) and an "Advanced" fold. Game settings
  does the same.

## Collection detail as tabs

Overview | To download | Ready | Installed | By hand | Run log

| Tab | Shows | Owns these actions |
|---|---|---|
| Overview | summary tiles, the one next step, the last run | none; the header primary is the next step |
| To download | rows still missing | Open next N pages, Look in Downloads, Download all (table header) |
| Ready | downloaded files waiting | Install N mods… (table header) |
| Installed | mods installed from this collection | Enable all (n of N) (table header) |
| By hand | mods with a manual step, each with its numbered steps | Open page, I have it |
| Run log | the run card and its per-file outcome | Cancel, Close |

The header has one primary, which is the next step for the collection (Install N mods, else Look in Downloads), and a
"⋯" with Remove collection. Search is in the tab's table, not the page. Counts sit on the tab labels.

## What changes in the demo

- `?old` in the address shows the floating bars as they are today; the default shows the proposal.
- Collections list, Collection detail, Installed and Versions use the header primary and "⋯".
- The floating bar now only shows "unsaved changes" on those pages, never two bars.
- Collection detail has the tabs above.
- Other pages in the audit still have their bars in the demo and are the next ones to move.

## Nexus account (wizard Mods step and Settings)

One compact card, the same in both places: avatar and name, a Premium or Free chip, one line ("Downloads
automatically · 450 requests left this hour") and one "⋯" with Check now, Replace key and Remove key. "Kept in" and the
request counts sit behind the "⋯" as muted details. Without a key the card is one primary "Connect Nexus account" with a
paste field and a "Where do I get a key?" link.

## Collection rows

- One model: the tabs (To download, Ready, Installed, By hand) replace the status chips. Search and a small "Show
  disabled" toggle sit above the table.
- A row is: number, name, the source as muted text, one status column (Present, Ready, To download, By hand, Failed with
  its reason below the name). Download and Open page show on hover or focus; a failure or a wait stays visible.
- Rows are separated by a thin divider, not cards. Groups have more space between them and a sticky header with a thin
  progress bar, the count ("1 of 30 present") and the group's bulk action ("Download all (29)").

## Benchmarks, Side by side and the Stability log

- **Benchmarks**: results first (one headline sentence, the tiles, a history of the last five runs). "Run benchmark" is
  the one primary in the header; its "▾" menu holds the game window and the settings choice (remembered, one hint line).
  Routes, settings editing and the chart sit under a closed "Details".
- **Side by side**: each setup is named "Profile · Version", cut with an ellipsis and the full name on hover, never an id
  or a path. One headline ("X is 12 % faster than Y") sits above the two pictures. The location, zoom and any failure log are
  under "Details". One primary (Take pictures) plus "⋯" (change a profile, show one picture).
- **Stability log**: closed under "Details" on the run's result. The visible line is the warning chip (it jumps to the
  warning), one summary line and the warning itself. Opened: one toolbar row with search, a "Warnings only" toggle and
  a "⋯" (Export, Expand). No run picker: the log follows the run chosen in the history.

## Page chrome and the three levels of action

Floating bars are gone, so a page's critical actions must never scroll out of view.

- The **page header** (icon, title, count, primary action, "⋯") is pinned at the top of every page. It has a solid surface,
  a fixed height (72 px) and a divider with a soft shadow that appears once content scrolls under it. Search and tabs may
  sit in the pinned area when the page has them.
- Three levels, visibly different so it is clear what acts on what:
  1. **Page actions**: a filled primary button in the pinned header.
  2. **Group actions**: small and tonal, in the group header, which is sticky within the group, just under the page header.
  3. **Row actions**: ghost or icon buttons, shown on hover or focus.
- Demo test: `demo/test/header.js` checks that the header stays at the top, at its fixed height, after scrolling, and that
  the divider shows.

## Installed page

- Built into the engine and Generated LOD fold into one quiet "Managed by the Toolbox" group, folded by default.
- Group headers align to one left edge; a group is spacing and a divider, not a card.
- The empty state is one line of text above the groups. It never repeats the header's Install action. The header count says
  what it counts ("No mods of your own", or "4 of 5 enabled").

## Collections page and the catalog

- The page lists only the collections you have added, as a plain list (no "Bundled" or "My collections" containers). Each row
  has its name, one line of description and one small status: "Installed ✓", "Installing 120 of 332", "Needs 3 by hand",
  "Update available" or "Not started". No download or install control is in the list; those live inside the collection.
- The one primary in the pinned header is **Add a collection**; "⋯" holds Export profile.
- Add a collection opens the **catalog**, with a section for each source: Bundled with the Toolbox (several), From Nexus (a
  link or slug), From a file (import). Each catalog card shows its name, two lines of description, the mod count and size,
  whether it requires TTW, and whether it is already added.
- Candidates to bundle (list files of mod references only, never mod data; nothing is implemented before the owner
  approves, and the terms of each guide are not yet checked):
  - Beautiful (bundled today) and a lighter variant, Beautiful Lite.
  - Wasteland Survival Guide base (New Vegas), and the same with TTW. Terms to read first.
  - Essentials: fixes only (a small list of our own choosing; no terms question).
  - A Viva New Vegas style list of essentials. Unclear: its terms must be read before it is referenced; the owner decides.

## Every page, and the "What changed" list

All pages now follow the rules in the demo (add `?old` to compare). The footer has a **What changed** button: a list of every item
that was asked for, each with a "Go to" that opens the page and state that shows it.

| Page | In the proposal |
|---|---|
| Load order | Only orderable plugins are listed; the fixed game and TTW files are one muted line ("10 game files load first, fixed"). Row actions on hover. |
| LOD | Status and the one primary first; profile, plugins left out and build facts under Details. |
| LOD settings | Fine-tune first; the rest under Advanced. |
| TTW install | A flow: the step's primary in the header; no floating bar. |
| System | The update status and primary first; versions, engine and folders under Details. |
| Doctor | A one-line verdict and only the things to look at, with their fix; all checks under "All checks". |
| Game settings | The first group of options; more options and the INI files (Advanced) folded. |
| Settings | The first three sections; the rest under "More settings". Nexus is the compact card. |
| Versions | The current version first; version actions on hover. |
| Setup wizard | Flat footer for Back and Next (a flow), not a floating pill. |
| Collection, Run log | The per-file outcome card first: downloaded, already there, failed, by hand. |

## Tabs and the "⋯" menu

When a page has tabs, every section is a tab. Settings, plugins and history are tabs, never content hidden behind a menu or a disclosure. The "⋯" menu holds only rare one-off actions (Export, Reset, Undo), never content or settings. A page with a single mode has no tab bar. Applied in the demo: Collections, Benchmarks, Stability, LOD, System, Doctor, Settings, and the installer choices of a collection.

## Lists: columns are fixed tracks

Buttons in one column of a list always have the same width and the same left x: the action track has a fixed width and the button fills it (`width:100%`). A button reads one word where it can ("Update", not "Update to 0.6.0"); the detail goes in the version column or a tooltip. The icon track and the chevron track exist on every row, empty where a row has none. Version and number text is left-aligned with tabular numerals so arrows and digits line up. `test/align.js` fails when a column's x or its buttons' widths differ between rows, and when a page that should show a list shows none.

## Page chrome and design-system rules (review 1)

- Top-level pages have no title bar: the sidebar names the page. What remains is a slim 44 px pinned toolbar (primary action, search, filters) when there is something to put in it, and no bar at all otherwise. Detail pages keep their combined 52 px top bar (back, name, chips, primary), because it shows context the sidebar does not. Status text belongs to the content (a hero or a status line), never to a header.
- One quiet section heading: normal case, 13 px, 600 weight, muted. No pip, no uppercase. A chevron appears only where a section really folds.
- Monospace is for file paths and INI lines only. Versions, counts and numbers are sans with tabular numerals.
- One progress component (`jbar`): label above, segmented bar, then percent (and the clock only for a run), then counts. Everything that shows progress uses it.
- Placeholders never leak: an unset value reads "Not set" in muted text. `test/text.js` fails on "${", "null", "undefined" or "NaN" in any page.
- Colour: teal for selection and primary, green for pass or installed, amber for warning or manual, red for failure, neutral for information. The update badge is teal.
- Profile-dependent pages (Installed, Load order, LOD, Versions, Benchmarks) show the profile name subtly in their context.

## One entry point per action per page

Each action has one entry point on a page, and the in-context one wins over a toolbar button: "New group" is the row at the end of the group list, "Add a collection" is the row at the end of the collection list. A toolbar or tab-bar button repeats nothing that a row already offers.

## The profile switcher

- The profile switcher is a chip in the top bar, right after the brand: a person icon, "Profile" and the profile name in bold, with a chevron. It opens the profile menu. One control owns profile choice; no other page repeats it.
- The menu lists the profiles with their status, then "New profile…", Duplicate, Rename and Delete.
- Pages that belong to one profile (Installed, Collections, Versions, Load order, LOD, Benchmarks, Stability, Side by side) show the profile name quietly in the footer next to the status, as "Profile · <name>". Pages that do not belong to a profile (System, Doctor, Settings) do not.
- Status colours: info is neutral grey; teal marks "update available" and the selected state. Blue is not used.

## The button system

One set of tokens in `demo/src/style.css` (last block, "THE BUTTON SYSTEM"); `demo/test/buttons.js` enforces it on every page and modal.

- **Radius:** 8 px for every rectangular control: buttons, chips, the search and profile chips, selects, segmented controls. Buttons inside a segmented control are 6 px. A split button keeps 8 px on its outer corners only. Nothing is a pill and nothing is square.
- **Height:** 32 px by default, 28 px compact (`.sm`, only inside dense rows and bars). Icon-only buttons are squares of the same height with the same radius.
- **Padding:** 14 px default, 10 px compact, icon gap 6 px. No control has less than 10 px at the sides.
- **Spacing:** buttons next to each other are at least 8 px apart; the only exceptions are the parts of a split button and a segmented control, which touch on purpose.
- **Variants:** primary (solid teal, one per page), secondary (quiet fill), ghost (text), danger (red text). Tabs are not buttons: they are an underlined row with no radius.

## Filter bar, paginator, tab bar and menus

- **One filter bar** (`fbar(key, opts)` in `demo/src/filterbar.js`): a search field, filter chips with counts, dropdown filters, a sort and a result count, in that order. Every part is optional; a sort-only bar (`search: false`) is used in narrow columns (Installer choices). Used by Installed, Load order, the collection tabs and Run log, the History lists (Benchmarks, Stability) and Versions. The bar is `.fbar[data-fbar=key]`; chips are `.segc` buttons with `data-act="fbf"`; the count is `.fbn`. Lists that other code reads (Installed `U.q`/`U.filt`, collection `UM.q`/`UM.filt`, Load order, Log) bind the bar to that state through `FB_BIND`.
- **Dropdowns** are the shared `hsel`: the menu is as wide as its trigger, grows to its longest item up to 360 px, then truncates with a tooltip. It never wraps. The selected row is highlighted in full with a check; a marker such as "current" is a small chip, not text. History lists have a Profile select and a Version select.
- **One paginator** (`pager(key, total)` returns `{a, b, html}`): "1-25 of 140", Prev, page numbers with ellipses, Next, and a page-size select (10, 25, 50, 100). It is hidden when the list has 10 rows or fewer. Used on History lists, Run log and Versions. A filter change returns to page 1. Markup is `nav.pager[data-pager=key]`.
- **Tab bar:** the selected tab's underline sits on the separator line (the bar draws its line as an inset shadow, so there is no gap). The bar sits a little higher than before. The action area `.tabact` is stretched to the bar, vertically centred, with no extra padding, so the right edge is the same on every page.
- **Overflow menus** use the vertical dots (`more` icon, tooltip "More actions"), never the horizontal ones.
- **Top bar** carries the brand, the profile switcher, search and Play. The engine version lives on System.
- **No needless scrollbar:** the page area reserves room for the floating action bar only when the page has one (`.mscroll.withbar`). `demo/test/noscroll.js` checks every page at 1280x860.
- **Collections** are rich card-rows (`.crow`, 88-110 px): icon, name, description, a meta line, installed progress (or "Installed") with an attention chip, and one primary action. The install call to action appears only on Overview (the next-step card) and Not installed.

## Icons: one per meaning

- **Sort**: a stacked up/down chevron pair on the label of a sortable column in the column header row (`shead`). Idle: both muted;
  active: the direction lit. A click cycles ascending, then descending; `aria-sort` is on the column header cell. The filter bar never sorts.
- **Dropdown or select**: a single chevron down (`chevd`), not circled, never a text glyph.
- **Expand or fold**: a chevron right that rotates to down (animated).
- **Menu**: three dots (`more`).
- **Navigation**: a left and a right chevron.
- No `▾`, `↕` or other text glyphs stand in for an icon.
