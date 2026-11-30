<!-- SPDX-License-Identifier: GPL-3.0-only -->
# Using the Toolbox

This page goes through the pages of raul's window. It keeps two things apart:

- **Current release:** what the latest release does today.
- **Demo:** what the [clickable demo](https://jorisjonkers-dev.github.io/rauls-trusty-toolbox/demo/) shows. The demo is the design standard for the next
  versions of the window. Its data is made up and it does not touch a game.

Try the demo yourself in the [guided tour](https://jorisjonkers-dev.github.io/rauls-trusty-toolbox/tour/).

## At a glance

| Page | Current release | Demo |
| --- | --- | --- |
| Setup | Seven steps | Eight steps when the profile has mods (Vanilla+, Beautiful, Hardcore or an imported collection) |
| Home | Yes | Yes |
| Installed | Yes | Yes, with groups and no tabs |
| Load order | Yes | Yes, with missing master warnings |
| LOD | Yes | Yes, with quality presets and fine-tuning |
| System | Engine and update page | Updates for all parts in one place |
| Doctor | Not yet | Yes |
| Settings | Yes | Yes |
| Profiles | Not yet | Yes |
| Stability tests, Benchmarks, Side by side | Not yet | Yes |

## The sidebar

The sidebar has three groups:

- **PLAY:** Home, Benchmarks, Stability tests, Game settings.
- **MODS:** Installed, Collections, Versions, Load order, LOD, Side by side.
- **SYSTEM:** System, Doctor, Settings.

The profile switcher and the Play button are in the top bar.

## Setup

**Current release.** Five steps: find New Vegas, choose whether you want Tale of Two Wastelands, make the folder for
your mods, run a quick check, done.

**Demo.** Welcome, then Game, Storage, Engine, TTW, Profile, Mods, LOD and Done. Vanilla+, Beautiful, Hardcore and an imported
collection each get the Mods step, which installs their mods in order; Empty skips it. Skip for now leaves the rest for its page. Each step shows what was
found, what went wrong (game not found, wrong folder, low space) and a busy state. If you close the window, setup
carries on where it stopped.

![The setup wizard in the demo](../design/screenshots/01-wizard-1-welcome.png)

## Home

**Current release.** A check list for the game folder, storage, Tale of Two Wastelands, load order and distant view,
and a Play button. Play checks your setup first.

**Demo.** One column: the check list, the active profile, your play time and when you last played. A badge
on the sidebar tells you when something needs doing. Play always rechecks the setup, and tells you what is wrong in
plain words.

## Mods

**Current release.** Install a mod from its archive. A mod with an installer asks its questions in the window. Enable
and disable mods, move them up and down, remove them, and undo the last change.

**Demo.** Installed holds the mods in groups you name. Drag a mod into another group, or move it with the keyboard. A banner
reminds you when this exact setup has not been tested. Installed has no tabs: collections are on Collections, versions
on Versions, and the tests are pages of their own (see below).

![The Installed page in the demo](../design/screenshots/33-installed-list.png)

### Collections

A collection is a list of mods, with their groups, order and which are enabled, that raul installs in order from your
downloads. Beautiful is bundled and needs Tale of Two Wastelands. You can add a collection from Nexus, import one from a
file, export your profile as a collection, or enable all of a collection's mods for the current profile.

### Versions

**Demo.** A version is a saved point of a profile: its enabled mods and their order, plugins, Tale of Two Wastelands
choice, LOD settings and groups. Game settings are not part of a version. Nothing becomes a version until you save it:
the bar "You have unsaved changes" opens "View changes", where you create a new version or save to the current one.
You can go back to an earlier one, or forward again. The list stays.

## Stability tests, Benchmarks and Side by side

**Demo.** Three pages of their own. Stability tests and Benchmarks are in the PLAY group; Side by side is in MODS.

- **Stability tests:** loads 40 places and travels between them, about 20 minutes. If it passes, the setup is marked
  as tested stable and added to the known stable setups. A filtered log shows warnings and errors.
- **Benchmarks:** the frame rate, with a history over time.
- **Side by side:** location pictures, with zoom and pan. Each side picks a profile and a version, so you can compare
  two versions or two profiles. Scroll to zoom and drag to look around.

## Load order

**Current release.** Sorts your plugins with the LOOT sorting rules. raul shows every move and the messages from the
LOOT sorting rules first, and changes nothing until you press Apply.

**Demo.** The same preview, plus a warning when a plugin needs a master that is not on. The warning also shows
on Home and in the sidebar.

## LOD

LOD is what you see in the distance. Mods change the world, but the game's own distant view stays the old one.

**Current release.** Generates the distant land, objects and trees for exactly your load order. The result is one mod,
`Generated LOD (<profile>)`, and a new run replaces it. A settings page changes what is built.

**Demo.** A quality choice (for example Balanced or High), a state that says when the LOD is out of date
because mods changed, and fine-tuning for texture size and distance. A built LOD is reused: it remembers the mods,
order, quality and settings it was built from.

## Profiles

**Demo.** A profile is a whole setup: enabled mods, order, LOD, tests and versions. Installed mods and groups are shared,
so you install a mod once. Game settings are one set for every profile. Switch, duplicate, rename or delete a profile
from the profile menu in the top bar.

## Tale of Two Wastelands

**Current release.** TTW is built from your own Fallout 3 and New Vegas copies and the installer file from the TTW site.
raul checks the sources, shows where the output goes and how much space it needs, installs, and installs TTW as one mod.

**Demo.** The same four steps, started from Installed (the TTW group, or "Install TTW…" when it is not installed), from Home,
or from Settings. Step 2 is a TTW installer file row with Browse and Find.

## System

**Demo.** Checks for updates when you open it. Raul's Toolbox and the Engine each have their own row with an update
button, and "Update all" in the header runs the updates that are available. Each row lists its changes. Engine builds
are listed here, and you can switch between them. LOOT sorting rules have their own section with an update button.

## Doctor

**Demo.** One button runs every check, in four groups: game and storage, engine and Toolbox, mods and plugins, and this
profile (LOD, this version, Tale of Two Wastelands). Each problem has a button that fixes it or takes you to the right page.

## Settings

**Current release.** Game folders, the TTW installer file, raul's storage folder and the look of the window (including a high contrast mode).

**Demo.** Game installations, storage, the update check, the engine channel and appearance (high contrast, larger text,
reduced motion), and start setup again. Game settings is a page of its own in the PLAY group, one set for every profile.

## Keyboard

**Demo.** Ctrl+K opens a command palette that jumps to any page, and the question mark key lists the shortcuts. Both
work after setup is finished. Enter confirms a dialog and Escape cancels it.

## The same from the command line

Every page also exists as a command. See [Using raul from the command line](../USAGE.md) and the longer
[tour of the current window](../TOUR.md).
