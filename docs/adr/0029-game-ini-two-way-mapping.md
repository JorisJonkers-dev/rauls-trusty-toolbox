---
status: accepted
date: 2026-11-30
---
# A game setting is controlled by Raul or by a hand edit in the INI, never both

Fallout: New Vegas reads its settings from `Fallout.ini` in each Profile's folder. The game settings page (Settings,
"Game settings for <profile>" in the demo) and the INI files view both show the same values, so the two must agree.
Players also edit the INI by hand, and TTW and the game's own tools write to it. This ADR fixes how the two meet.

**Status: Accepted** (2026-11-30). The page is built against it; the first write to a real `Fallout.ini` follows it.

## The model

Raul keeps the settings as a TOML model, one file per install, not per Profile (the game settings page is global;
see Open points). Each field in the model names the INI section and key it maps to, and nothing else:

```toml
schema = "raul-game-settings/1"

[display]
resolution = { ini = "FalloutPrefs.ini Display:iSize W|H", value = [1920, 1080] }
borderless = { ini = "FalloutPrefs.ini Display:bBorderless", value = true }   # unverified, never written
display    = { ini = "Fallout.ini Display:iAdapter", value = "primary" }     # unverified, never written

[limits]
frame_cap  = { ini = "Fallout.ini Display:iFrameLimit", value = 120 }        # 0 is "Off"

[controls]
sensitivity = { ini = "FalloutPrefs.ini Controls:fMouseHeadingSensitivity", value = 5.0 }  # INI = value x 0.0007, ADR 0030
invert_y    = { ini = "FalloutPrefs.ini Controls:bInvertYValues", value = false }
```

Key names checked against public sources on 2026-11-30:

- `[Display] bFull Screen`: confirmed in community tweak guides for New Vegas (Step Modifications wiki, Viva New Vegas).
- `iPresentInterval` (V-sync): confirmed in the same guides (`iPresentInterval=0` disables V-sync).
- `iAdapter`, `bBorderless`: only seen in community config dumps and in Fallout 3/4 guides. **Not confirmed for
  New Vegas.**
- `iFrameLimit` (frame rate cap, in `[Display]` of `Fallout.ini`) and the other keys of the table below are not
  confirmed against `Fallout_default.ini` either; the page writes them on the owner's decision (see the table). Each must be checked against the game's own `Fallout_default.ini` before the first release; until then
  these three are marked unverified in the mapping and the page does not write them.

The section of each key in the table above also follows the community sources, not a Bethesda reference.

## The keys the page writes

Each row is one INI line the Game settings page reads or writes. "Written" says whether Raul writes the line; the three
unverified keys are shown read-only in the INI files view and their controls stay disabled. The "Source" column names where
the key was taken from; no key in the table has been checked against the game's own `Fallout_default.ini` yet, which is
the check that comes before the first release.

| Option (id) | File | Section | Key | Written | Source |
|---|---|---|---|---|---|
| Resolution (`res`) | FalloutPrefs.ini | Display | `iSize W`, `iSize H` | yes | Owner decision (FalloutPrefs.ini, not Fallout.ini) |
| Display (`display`) | Fallout.ini | Display | `iAdapter` | no | Config dumps only (unverified) |
| Window mode (`win`) | FalloutPrefs.ini | Display | `bFull Screen` | yes | Tweak guides (checked 2026-11-30, above) |
| Window mode, Borderless | FalloutPrefs.ini | Display | `bBorderless` | no | Config dumps only (unverified) |
| Frame rate limit (`cap`) | Fallout.ini | Display | `iFrameLimit` | yes | Owner decision (Display, Fallout.ini) |
| V-sync (`vsync`) | Fallout.ini | Display | `iPresentInterval` | yes | Tweak guides (checked 2026-11-30, above) |
| Upscaling (`up`) | FalloutCustom.ini | Display | `bEnableUpscaler` | yes | Owner decision |
| Look (`look`) | FalloutCustom.ini | Display | `sLookPreset` | yes | Owner decision (`Original`, `Modern`) |
| Shadow distance (`shadow`) | Fallout.ini | Display | `fShadowDistance` | yes | Owner decision (1500 times the step 1 to 5) |
| Texture filtering (`aniso`) | Fallout.ini | Display | `iMaxAnisotropy` | yes | Owner decision |
| Field of view (`fov`) | FalloutPrefs.ini | Display | `fDefaultFOV` | yes | Owner decision |
| Subtitles (`subs`) | FalloutPrefs.ini | Interface | `bGeneralSubtitles` | yes | Owner decision |
| Master volume (`vol`) | FalloutPrefs.ini | Audio | `fAudioMasterVolume` | yes | Owner decision (0.00 to 1.00) |
| Music (`music`) | FalloutPrefs.ini | Audio | `bMusicEnabled` | yes | Owner decision |
| Mouse sensitivity (`sens`) | FalloutPrefs.ini | Controls | `fMouseHeadingSensitivity` | yes | Owner decision; ADR 0030 |
| Mouse acceleration (`accel`) | FalloutPrefs.ini | Controls | `bMouseAcceleration` | yes | Owner decision |
| Vertical = horizontal (`vsame`) | FalloutPrefs.ini | Controls | `bMouseVerticalMatch` | yes | Owner decision |
| Invert mouse Y (`invy`) | FalloutPrefs.ini | Controls | `bInvertYValues` | yes | Owner decision |

Lines with no option are shown in the INI files view under "Other lines" and are written only after a hand edit:
`uGridsToLoad`, `bPreemptivelyUnloadCells` and `bInvalidateOlderFiles` (Fallout.ini), `bShowQuestMarkers` and
`iDifficulty` (FalloutPrefs.ini) and `bUseMyGamesDirectory` (FalloutCustom.ini).

## Ownership: one controller per field

Each field has exactly one controller, stored in the model next to its value:

- `raul`: Raul's control writes the value on Save. The INI line keeps the value Raul wrote; the page shows the control.
- `hand`: the INI differs from the value Raul last wrote, so a person edited it. The page shows the value as read, marks
  it "Edited in the INI", and disables Raul's control for that field. A person hands the field back with "Use Raul's
  value", which writes the model value over the INI line.

The controller is stored with the set, not decided by timing or by "last writer wins": `hand` names the options a hand
edit controls, and it is saved with the set and changed only by the page's "Edit in the INI file instead" switch. An
option under a hand edit shows its INI text as read, marks it "Edited in INI" and disables its control; turning the switch
back asks first ("Go back to the slider?"), and then Raul's value replaces the INI text on Save. The page says which
controller holds a field in plain words and never shows a control that would silently lose to a hand edit.

## Two-way mapping

**INI to model** (on open, and when the file's modification time changes): each mapped key is read case-insensitively
(as `game_ini.rs` does for the archive list), and the value becomes the field's value. A mapped key that is missing
keeps the default from the model and is written on the next Save. Unmapped lines, comments, section order and
line endings are kept byte for byte. Raul never rewrites a line it does not own.

**Model to INI** (on Save): only the fields whose controller is `raul` are written. Each write replaces the value part of
one `key=value` line in its section, or appends the line to its section when the key is absent; a missing section is
appended at the end. The write goes through a temporary file in the same folder and a rename, so an interrupted save
never leaves half a file (the same rule as the journal in ADR-0020).

**Round-trip test.** For every mapped key: parse the INI, write the model back, and the bytes are unchanged when no
field changed. A fixture with comments, unknown keys, odd case and a missing section must round-trip, and a changed field
must change exactly one line. Fixtures are synthetic; no game file is in the repository.

## The INI files view

The view lists the INI files of the Profile with their path (right-aligned so the end stays visible), a line count, and
each mapped key with its controller. Editing a mapped field in the view sets its controller to `hand`, like an edit made
outside Raul. Unmapped text is shown read-only and is never edited from Raul.

## Open points

- **Global or per Profile: decided, global.** The owner decided this earlier (F-GAME-01 in
  `docs/redesign/FUNCTIONALITY.md`: one set for every profile). The demo on `origin/main` already shows it that way: the
  Settings page has no per-profile game section and the Game settings page (`docs/design/demo/src/game.js`) is global.
  An earlier draft of this ADR said the demo showed a per-profile section; that was read from an outdated checkout.
- **Frame cap "custom" value** sits beside the list (60, 90, 120, 144, Off), so the model stores the number, and the list
  is only a set of shortcuts to it.
- **Display choice.** `primary` or a display name is stored as text; the name is resolved against the displays the game
  sees at start, and a missing display falls back to primary with a line on the page.

## Consequences

- Hand edits are never lost to a Raul save, and Raul's values are never silently overridden by a hand edit that the page
  does not show.
- The model is small and readable in TOML; the INI stays the file the game reads.
- Each new mapped key needs its default and its round-trip fixture before it reaches the page.
