# A tour of raul

The [README](../README.md) is the short version. This page walks through raul's window, page by page.

The sidebar has three groups: **PLAY** (Home, Benchmarks, Stability tests, Game settings), **MODS** (Installed,
Collections, Versions, Load order, LOD, Side by side) and **SYSTEM** (System, Doctor, Settings). The sections below
follow the PLAY and MODS groups; Play also covers the SYSTEM group.

The pictures below are raul's own pages with made-up example data, drawn by
`cargo run --example pictures -- <folder>` in `crates/raul-gui` and copied to `docs/images/tour`.

## Setup

The first start walks through eight steps: a welcome, find New Vegas (Steam, GOG and Epic libraries are searched),
choose the storage folder, set up the engine, add Tale of Two Wastelands if you want it, choose a starting profile,
build the LOD, done.

<p align="center"><img src="images/tour/setup-game-found.png" alt="Setup, step 2 of 8: the game folder found, with its version and DLC" width="800"></p>

## Play

**Play** starts the game on the nv-rs engine, which is built into raul. The engine's graphics presets and its F10
overlay are described in the [nv-rs README](https://github.com/JorisJonkers-dev/nv-rs#readme). Settings holds the game
folders, the TTW package and raul's storage folder; Game settings is a page of its own in the PLAY group, one set for
every profile. System checks for a new release only when you ask, and an update keeps the version before it so you can
go back.

## Installed

Install a mod from its archive; a mod with an installer (FOMOD) asks its questions in the window. Mods can be enabled
and disabled, moved up and down, and removed, and the last change can be undone. This page is
[nvmod-rs](https://github.com/JorisJonkers-dev/nvmod-rs) at work.

<p align="center">
  <img src="images/tour/mods-listed.png" alt="The Mods page: a list of mods with their priority, and the selected mod's actions" width="49%">
  <img src="images/tour/mods-install-questions.png" alt="Installing a mod with an installer: raul asks the installer's questions" width="49%">
</p>

## Load order

Sort the plugins with the LOOT sorting rules. raul shows every move and the rules' messages first, and changes
nothing until you press Apply. Sorting is [loot-rs](https://github.com/JorisJonkers-dev/loot-rs).

<p align="center"><img src="images/tour/load-order-preview.png" alt="The Load order page: a preview of three moves with the masterlist's messages, and an Apply button" width="800"></p>

## LOD

Generate the distant land, objects and trees for exactly your load order. The result is one mod on the Installed page,
`Generated LOD (<profile>)`; a new run replaces it. The LOD page has four tabs: Build, Settings, Plugins and History. The Settings tab changes
what is built. The generator is
[lodwright-rs](https://github.com/JorisJonkers-dev/lodwright-rs).

<p align="center">
  <img src="images/tour/lod-generated.png" alt="The LOD page after a run: what was read and written, and every block generated" width="49%">
  <img src="images/tour/lod-settings-defaults.png" alt="The Settings tab of the LOD page: worlds, terrain, land textures, water, objects and trees" width="49%">
</p>

Why it matters: with mods, the game's own distant view no longer matches the world you walk through. On a 312-mod Tale
of Two Wastelands profile, a LOD generated for that load order brings back the dishes on Black Mountain and the
casinos and buildings of the Strip (right):

<p align="center">
  <img src="images/lod-modded-black-mountain.jpg" alt="Black Mountain from above: without a generated far view the dishes are missing; with lodwright's they are there" width="100%">
  <img src="images/lod-modded-strip.jpg" alt="The Strip from above: without a generated far view casinos and buildings are missing; with lodwright's they are there" width="100%">
</p>

## Tale of Two Wastelands

TTW is built from your own Fallout 3 and New Vegas copies and the installer package you download from the TTW site;
both games stay untouched. raul checks the sources, shows where the output goes and how much space it needs, installs,
and adds TTW to the Instance as one mod. The installer is [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs).

<p align="center">
  <img src="images/tour/ttw-file-ready.png" alt="TTW, step 2 of 4: the TTW installer file found" width="49%">
  <img src="images/tour/ttw-installing.png" alt="TTW installing at 25 percent" width="49%">
</p>

The same steps as commands are in [USAGE.md](USAGE.md).
