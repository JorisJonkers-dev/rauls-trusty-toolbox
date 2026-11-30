# User stories: game settings (the Game settings page, the game's INI files)

Source: the clickable demo: `game.js` (GS_FIELDS, GS_UNKNOWN, GS_MODINIS, gsUi, gsIni, gsMatch, gameHooks),
`pages.js` (PAGES.game, versionBar for the unsaved settings bar). Gherkin: `redesign/features/game-settings.feature`.

Game settings are one set for the whole toolbox: every profile sees the same values. Edits stay pending in the
unsaved settings bar (bottom right) until "Save changes". Setup finished; profile Hardcore active unless a story
says otherwise. Screens marked (new) are not captured yet.

### US-GAME-01 Open Game settings and see its options
As a player, I want the game's options in one place, grouped by what they change.
Acceptance:
- The page "Game settings" shows the subtitle "17 options" (with "· <n> edited in INI" when lines are edited).
- Two tabs: "Options" (default) and "INI files".
- The options are grouped in "DISPLAY", "GRAPHICS", "GAMEPLAY", "AUDIO" and "CONTROLS".
- The sidebar item "Game settings" is in the PLAY group, after "Stability tests".
Screens: 120-game-options (new)
Demo handlers: PAGES.game, gsTab, gsUi

### US-GAME-02 Game settings are one set for every profile
As a player with several profiles, I want the game's settings to stay the same when I switch profile.
Acceptance:
- A value saved in one profile is shown in every other profile.
- The unsaved settings bar belongs to the Game settings page only.
Screens: 121-game-settings-other-profile (new)
Demo handlers: gsSaved (S.g.gs), gsDone

### US-GAME-03 Changes wait in the unsaved settings bar until I save them
As a player, I want to try several settings and keep them only when I say so.
Acceptance:
- A change shows the bar at the bottom right with "Unsaved settings", "Discard" and "Save changes". It replaces the changes bar of the other pages.
- "Save changes" saves the values and removes the bar; the toast "Game settings saved" appears.
- "Discard" drops the pending values; the saved ones come back.
- Setting a value back to the saved value removes the bar.
Screens: 122-unsaved-bar (new), 123-game-settings-saved (new)
Demo handlers: gsSave, gsDiscard, gsDone, versionBar (gbar)

Note for the app: the demo shows a toast on save; the toast rules (docs/design/README.md) allow toasts only for background work, errors, off-screen effects and undoable removals. Decide before the app copies it (see the report on the demo bugs).

### US-GAME-04 Choosing the saved value again clears the bar
As a player who changed a setting and changed it back, I want no unsaved state left over.
Acceptance:
- After the value is back to the saved one the bar is gone.
Screens: (covered by 122-unsaved-bar)
Demo handlers: gsDone

### US-GAME-05 Display and resolution
As a player with two screens, I want the resolution choices to match the display I pick.
Acceptance:
- "Display" lists "Primary display", "DELL U2720Q · 3840×2160" and "LG 27GL850 · 2560×1440".
- "Resolution" lists the sizes the display can show: "1280 × 720", "1920 × 1080", "2560 × 1440" for the primary display, plus "3840 × 2160" for the 4K display.
Screens: 124-display-choices (new)
Demo handlers: gsSizes, GS_DISPLAYS

### US-GAME-06 Borderless window mode uses the display's resolution
As a player who plays borderless, I want the resolution to follow the display.
Acceptance:
- "Window mode" has "Fullscreen", "Borderless" and "Windowed".
- With "Borderless", "Resolution" reads "Uses the display’s resolution" and has no choice; "Windowed" brings the choice back.
Screens: 125-borderless (new)
Demo handlers: gsCtl, gfxSeg

### US-GAME-07 A custom frame rate limit
As a player who wants an exact limit, I want to type it.
Acceptance:
- "Frame rate limit" lists "60", "90", "120", "144", "Off" and "Custom…".
- "Custom…" shows a number field labelled "Frame rate limit in fps" with "fps" after it; the field takes 20 to 500 (anything else shows "Use 20 to 500").
- A valid number sets the limit and shows the unsaved bar.
Screens: 126-frame-cap-custom (new)
Demo handlers: gsCap, U.capEdit

### US-GAME-08 The graphics, gameplay, audio and controls rows
As a player, I want each option to say what it does.
Acceptance:
- Upscaling: help "Smaller render, sharper, more FPS", choices "Off" and "FSR".
- Look: help "Original is the game’s own light", choices "Original" and "Modern".
- Shadow distance: slider from "Near" to "Very far". Texture filtering: "Off", "4x", "8x", "16x" (help "Sharper at steep angles").
- Field of view "75°"; "Subtitles" and "Music" are switches; Master volume "80 %".
- CONTROLS: "Mouse sensitivity" (slider), "Mouse acceleration", "Vertical = horizontal" (help "Same speed up and down"), "Invert mouse Y", then "Match sensitivity from".
- V-sync is a switch in DISPLAY.
Screens: 127-graphics-rows (new), 128-controls-rows (new)
Demo handlers: GS_FIELDS, gfxTog, gfxVsync, gfxSeg, IN.gfx

### US-GAME-09 Edit an option in the INI file instead
As a player who knows the INI, I want to set one option by its line.
Acceptance:
- The details of a row hold the switch "Edit in the INI file instead" (labelled "<option>: edit in the INI file instead").
- Switched on, the row shows the raw line value in monospace with "Open in INI" and the tag "Edited in INI"; the control is no longer shown.
- Switched off, the confirm "Go back to the <slider | switch | list | buttons>?" says "Your INI value (…) will be replaced by <value>." with "Use <kind>" and "Keep INI value".
- "Use <kind>" returns the option to its control and the unsaved bar appears.
Screens: 129-edit-in-ini (new), 130-go-back-to-slider (new)
Demo handlers: gsHand, gsHandOff

### US-GAME-10 The INI files tab shows the game's files as lines
As a player, I want to read the INI files as they are.
Acceptance:
- "Game files": "Fallout.ini", "FalloutPrefs.ini", "FalloutCustom.ini".
- "Mod files": the INI files of the enabled mods (for Hardcore "nvtf.ini" and "NVAC.ini"), or "No enabled mod ships an INI." when none does.
- A game file shows the sections "EDITED IN INI" (editable lines), "SET IN OPTIONS" (lines an option sets, tagged "Set in Options", with "Open option") and "OTHER LINES" (lines with no option, editable).
Screens: 131-ini-files (new)
Demo handlers: gsIni, gsFile, iniFile

### US-GAME-11 Edit a line in the INI file
As a player, I want to change a line directly and save it with the other changes.
Acceptance:
- A line in "EDITED IN INI" or "OTHER LINES" has an editable field; typing changes the value and shows the unsaved bar.
- "Save changes" saves it; the Options tab shows the new value.
Screens: 132-ini-edit (new)
Demo handlers: IN.gsRaw

### US-GAME-12 Jump between an option and its INI line
As a player, I want to go from an option to its line and back.
Acceptance:
- "Open in INI" on an edited option opens the INI files tab on the file of that option, with the line highlighted.
- "Open option" on a line set in Options opens the Options tab with that row open.
Screens: 133-open-in-ini (new)
Demo handlers: gsLine, gsGo

### US-GAME-13 Mod INI files are read only
As a modder, I want to see the INI a mod ships, without changing it here.
Acceptance:
- A mod's file (for example "NMCSky.ini" from "Nevada Skies") is listed under "Mod files" with the section "<file>" and "Read only".
- A line that a game option also sets shows "Overridden by <option>" with the button "Show", which opens that option.
Screens: 134-mod-ini-read-only (new)
Demo handlers: GS_MODINIS, gsModFiles, gsGo

### US-GAME-14 Match the mouse feel of another shooter
As a player who moves from another shooter, I want my mouse to feel the same.
Acceptance:
- The row "Match sensitivity from" (subtitle "Same mouse feel as your shooter") opens the choices "CS2", "Valorant", "Apex Legends" and "Overwatch 2" and the fields "Sensitivity" and "Mouse DPI".
- The result reads "≈ <n> cm per 360°".
- "Use this" sets "Mouse sensitivity" from the value, turns "Mouse acceleration" off and "Vertical = horizontal" on, and shows "Mouse sensitivity set to <value>", "Mouse acceleration turned off" and "Vertical sensitivity matched to horizontal". The unsaved bar appears; "Save changes" keeps them.
Screens: 135-match-sensitivity (new), 136-match-applied (new)
Demo handlers: gsSensGame, gsSensIn, gsSensUse, gsMatch

### US-GAME-15 Match sensitivity says when the slider cannot reach the value
As a player with an extreme value, I want to know the slider is at its limit.
Acceptance:
- When the value needs a slider setting outside 1 to 10, the text "The slider is as close as it goes" is shown under the result.
Screens: 137-match-clamped (new)
Demo handlers: gsMatch (clamped)

### US-GAME-16 Match sensitivity is blocked when the INI sets mouse sensitivity
As a player who edits the mouse sensitivity line, I want the slider and the INI not to fight.
Acceptance:
- While "Mouse sensitivity" is edited in the INI, the row says "Mouse sensitivity is edited in the INI" and "Use this" is disabled.
Screens: 138-match-blocked (new)
Demo handlers: gsMatchRow (hand)
