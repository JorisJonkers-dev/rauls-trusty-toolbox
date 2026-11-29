# Motion bench

Finds objects whose parts come apart on screen while the player moves: parts that bounce, lag, or follow the camera and
snap back. It makes its own small world and room, plays scripted moves in the engine and measures every picture.

All meshes, textures and records are generated. Nothing is copied from the game, but the engine needs an installed
Fallout: New Vegas to run. No generated file or picture belongs in this repository.

## Run it

You need Python 3 (no packages), a `raul` built with the `engine` feature, and the game folder.

```sh
python3 tools/motion-bench/run.py --raul <raul> --base <game folder> --out <folder outside the repository>
```

| Option | What it does |
| --- | --- |
| `--name <name>` | names this run's results, to keep two builds apart |
| `--place room` or `--place world` | runs one place only (the default is both) |
| `--set NV_X=VALUE` | sets an engine switch; repeat it for more |
| `--window` | starts the game with `raul run`, in a real window, as a player does |
| `--keep` | keeps every picture (some 2 GB a place); otherwise only those that show a fault are kept |

| Exit status | Verdict | Meaning |
| --- | --- | --- |
| 0 | OK | no part moved off its place |
| 1 | FAULT | a part moved; the report names the fixture and its worst frame |
| 2 | INVALID | the run proves nothing, for example because the view did not move |

Each run writes `result.json` and the engine's log to `<out>/runs/<name>/<place>/`.

**Check that a run can fail before you trust that it passed.** Run a build with the fault and a build without it. Open
the pictures before you report a fault: something drawn over a box, such as a message, also looks like one.

## How it works

Each fixture is a red box with a green box above it. They look alike, and differ in how the mesh places the green box:
by its vertices (`baked`, the control), an offset, a turn, a scale, a parent node, triangle strips or a collision body.

The player strafes, walks and jumps, and never turns. So each green box stays straight above its red box, with the same
gap in every fixture. A picture counts as bad when a green box is more than 4 pixels off.

`shape-odd-turn` and `node-odd-turn` are turned by angles that are not a multiple of 90 degrees. Keep them: 0 and 1
have mostly zero bits, so a cache that hashes a transform's bits can treat the other fixtures' transforms alike.
`node-odd-turn` found a world-view cache that did not notice a moved camera. No other fixture did.

## What the runner sets

- **As for a player:** the engine takes a scripted run for a test, which by default means no fixes and no render thread.
  The runner sets `NV_PRESET=fixes` and `NV_RENDER_THREAD=1`. It also reads the log, and a run without the render
  thread it asked for is INVALID.
- **No add-ons:** the game loads the add-ons it finds even when `plugins.txt` leaves them out, and their messages cover
  the view. The runner uses a copy-on-write copy of the game without them, so `--out` must be on the game folder's
  volume and the file system must support such copies (APFS, Btrfs, XFS). The game folder itself is only read.
- **Its own Instance:** it is in `--out`. No other Instance, Profile or save is read or changed.

## Limits

- It covers rigid objects only: no skinned meshes, characters or animation.
- The view never turns, so it cannot find faults that need a turn.
- It has only been run on macOS.

## Tests

```sh
python3 -m unittest discover tools/motion-bench
```

They need neither the game nor the engine, and CI runs them.
