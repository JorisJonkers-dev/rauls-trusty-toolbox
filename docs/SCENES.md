# Pictures, soaks, sweeps and benches of the game

`raul scene` and `raul bench game` start the game straight at a place, with no main menu, in a frozen world (fixed
hour and weather, no moving creatures), and take pictures, hold places for a number of frames, sweep many places or
measure frame times. The work is the engine's own scene library (`fork-scene`, described in nv-rs `docs/fork/SCENE.md`), linked into
`raul` and run in its process; `raul` resolves what the bare tool wants by hand. Terms: [Place, Place file, Variant](../GLOSSARY.md). The decision
is [ADR-0022](adr/0022-scene-runs-and-the-in-game-bench-are-raul-commands.md).

## Take a picture pair of your modded game with and without generated LOD

You need a Profile that has a generated LOD Mod (`raul lod generate`). The game is the Instance's base copy, the one
`raul run` plays (`--game <dir>` names another; without an Instance the `game.newvegas` setting is used). Three
commands:

```
raul scene places                      # once: writes mojave-day.toml and mojave-night.toml here, to read or edit
raul scene run --places mojave-day     # one game start with the LOD Mod, one without it, then the difference
raul scene run --places mojave-night --only night-strip-skyline-from-south   # the same pair by night, one place
```

`raul scene run` finds the Profile (`--profile`, else the Instance's selected one), lays its enabled Mods over the game
folder in priority order, loads its active Plugins in Load order, and draws every place once with the generated LOD Mod
(variant `with-lod`) and once without it and without the stub Plugin it carries (`without-lod`). It prints the folder of
the pictures, `<raul data folder>/scene/<Profile>/<UTC time>/<variant>/pictures`, and then, for each place, how much the
two pictures differ (mean and maximum channel difference, share of pixels changed).

**Open both pictures of each name before you say anything about them.** A difference number alone never passes or fails
a view; a picture with a menu, blur or a cursor in it is not evidence, so take it again.

- `--variant <name>=<source>` picks the variants yourself, any number: `profile`, `profile-without-lod`, `game` (no
  Mods) or a folder of data laid over the game, for example a LOD folder a Component is being tried on.
- `--only a,b` takes some places of the file; `--grids 9` loads a square of 9 by 9 cells; `--quick` takes small, fast
  pictures; `--resolution 1920x1080`.
- `--out <dir>` puts the results elsewhere; `--game <dir>` names another game folder.
- `raul scene compare <a> <b> [--noise <a2>]` compares two pictures, or two folders by file name. `--noise` is a second
  run of the first folder; what differs between those two is left out of the difference.

### Place files

A place file is TOML, version 1: a name, a world and coordinates, or a map marker plus an offset, or an interior cell or
a door, and optionally the heading, a free camera, `fov`, `fog`, `far`, `hour` and `weather`. The two files `raul`
carries (four Mojave places, by day and by night) are examples with only coordinates and editor ids in them; the full
list of keys is in nv-rs `docs/fork/SCENE.md`. The hour of a view is a key of its place (`hour = 22.5`), not a flag.

## Soak, sweep and bench

```
raul scene soak  --places mojave-day --frames 300   # hold each place 300 frames; counts stops, errors, warnings
raul stability   --places <list>                    # the stability test: a place that stops or hangs is recorded, the sweep goes on
raul stability   --suite rapid                      # the Rapid test: the 10 places most likely to crash (nv-rs sweep-rapid.toml)
raul stability   --suite extended                   # the Extended test: the Mojave sweep (--places sweep-capital for TTW's places)
raul scene sweep --places <list>                    # the same sweep under its older name
raul bench game --suite route --save-baseline mine  # once
raul bench game --suite route --baseline mine       # after a change; compares with the baseline
raul bench game compare <a/summary.json> <b/summary.json>
```

These draw the Profile's Staging tree over the game folder. A bench measures time, so it takes the machine's game
lock exclusively and waits until no other game runs; it is never run by CI. `raul bench` and `raul bench compare`
(the synthetic suite and its history) are unchanged and never start the game. Frame times of a soak are not a
measurement. Two runs of the same build differ by a few per cent: a change below that is not a finding.

A bench goes straight to its first place, the way the stability test does: no main menu and no intro movie (both run at a
locked 60 fps and measure nothing). `--window headless|minimized|fullscreen` says how the game's window is; without it the
person's setting is used (the Benchmarks page's "Game window", `benchmark_window` in `settings.toml`; minimized by default).
Headless makes no window at all (it draws offscreen). Minimized makes a framed window and minimizes it at once, silent,
without pacing its frames to the display; it can be opened to watch. Full screen is the borderless window over the screen
with the frame rate counter on. Keys and the mouse never reach the game, in any mode (closing the window still ends the
run). Sound is off in every mode, and off whenever the game's window is minimized. The stability test starts the game in
the same window. Every window setting is passed in every mode, so the engine's own default (minimized) never fills one in.

The Benchmarks page runs the `route` suite: Goodsprings's street, the top of Hoover Dam, Freeside's main street, the
Strip's street and Big MT's plaza in front of the Think Tank (skipped, with a log line, when Old World Blues is not in the
load order). Each place stands on a marker the game puts people on, or where a door or gate the player walks through
leads. At each place the player walks a route a player would walk there, planned with the game's own NPC pathing on
the navmesh and walked once, one way, at a fixed walking speed, facing along the route (nv-rs `docs/fork/SCENE.md`,
"Routes"): Goodsprings's main street, the top of the dam, Freeside's main street to the Atomic Wrangler, the Strip from
the north gate toward the Lucky 38, and across the Think Tank's plaza. A route the pathing finds no path for skips its
place (`no path` in the log) and the run goes on. The engine writes the routes it walked beside the summary
(`routes.json`); `raul` reads them with the summary, and the Benchmarks card draws a small map of each place's route under
the result, or says the place had no path. An engine without routes turns the player once around at each place and walks
a few steps out and back, the same in every timed pass, and the card draws no maps. People and creatures stay, with their AI running
(`NV_SCENE_ACTORS=1`, `NV_SCENE_AI=1`; the hour, the weather and the interface stay frozen),
and no movie plays (the opening quest's intro movie included).
A place the engine finds at a frame cap (a limiter, or a rate at a usual cap value) is flagged in the summary, left out of
the run's numbers, and named under the result in the window. While a run goes, the Benchmarks card shows the place and the
current frame rate. This needs an engine that knows the settings (nv-rs `docs/fork/SCENE.md`); an older one ignores them.

## What raul does for you

- The Profile's Mods, Plugins and Load order are resolved by `raul`; no overlay folders or plugin lists by hand.
- The game folder comes from `raul config`; results go under raul's data folder (`RAUL_DATA_DIR` moves it).
- Every game start carries a label (`raul-scene-<command>-<Profile>-<variant>`) and, where the machine's capping
  program (`gamerun`) is installed, a hard memory limit with no swap; without it raul says so and starts uncapped
  (`--no-cap` asks for that, `--mem 8G` changes the limit).
- The game is a child process started from raul's own binary in the play mode, with the label and the memory cap above;
  a build without the engine refuses unless you pass `--viewer <program>`.

## Limits of this first version

- Linux only: the tool takes locks with `flock` and limits memory with systemd scopes. Other systems get a plain refusal.
- The engine's scene library is linked into `raul` and runs in its process (there is no `nv-rs-scene` program to find and
  no `RAUL_SCENE_TOOL`); a sweep therefore has no supervising child, only the game is a child process.
- No `--json` yet; the window has no Scene page yet.
