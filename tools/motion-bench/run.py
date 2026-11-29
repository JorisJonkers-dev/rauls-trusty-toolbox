#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Runs the motion bench: makes the data, plays the scripted moves in the engine, measures the pictures.

Works in its own Instance under --out; no other Instance or Profile is read or changed, and the
game folder is only read. Exit status: 0 OK, 1 FAULT, 2 INVALID (the run proves nothing).
"""

import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time
import zipfile

import generate
import measure

FPS = 120
FIRST = 1500  # after the loading fade
LAST = 1979
SHOTS = (FIRST, LAST)
# frame:key:frames held. Scan codes: D 20, A 1E, W 11, S 1F, space 39.
MOVES = "1510:20:40,1560:1E:80,1650:20:40,1700:11:30,1740:1F:30,1780:39:6,1840:20:40,1870:39:6"


def call(words, **kwargs):
    done = subprocess.run([str(w) for w in words], capture_output=True, text=True, **kwargs)
    if done.returncode:
        sys.exit(f"failed ({done.returncode}): {' '.join(map(str, words))}\n{done.stdout}{done.stderr}")
    return done.stdout


ADD_ONS = (
    "deadmoney",
    "honesthearts",
    "oldworldblues",
    "lonesomeroad",
    "gunrunnersarsenal",
    "caravanpack",
    "classicpack",
    "mercenarypack",
    "tribalpack",
)


def base_without_add_ons(base, folder):
    """A copy of the game without its add-ons, sharing its disk blocks until one side changes.

    The game loads an add-on it finds in Data even when plugins.txt leaves it out, and each one
    opens a message box over the view. Links won't do: staging leaves linked files out, and through
    a hard link a write would reach the game's own file.
    """
    if folder.exists():
        return folder
    clone = ["cp", "-Rc"] if sys.platform == "darwin" else ["cp", "-R", "--reflink=always"]
    part = folder.with_name(folder.name + ".part")
    shutil.rmtree(part, ignore_errors=True)
    (part / "Data").mkdir(parents=True)
    keep = [p for p in base.iterdir() if p.name.lower() != "data"]
    call([*clone, *keep, part])
    keep = [p for p in (base / "Data").iterdir() if not p.name.lower().startswith(ADD_ONS)]
    call([*clone, *keep, part / "Data"])
    part.rename(folder)
    return folder


def make_instance(raul, base, out):
    base = base_without_add_ons(base, out / "game")
    data, instance, archive = out / "generated", out / "instance", out / "motion-bench.zip"
    for old in (data, instance):
        shutil.rmtree(old, ignore_errors=True)
    generate.write(data)
    with zipfile.ZipFile(archive, "w") as z:
        for path in sorted((data / "data").rglob("*")):
            if path.is_file():
                z.write(path, path.relative_to(data / "data"))
    call([raul, "init", "--instance", instance, "--base", base])
    call([raul, "target", "nv-rs", "--instance", instance])
    call([raul, "profile", "create", "--instance", instance, "--name", "Default"])
    call([raul, "install", archive, "--instance", instance])
    # Only the game's master and the bench: the add-ons open message boxes over the view.
    listed = (instance / "profiles/Default/plugins.txt").read_text().splitlines()
    for plugin in listed:
        if plugin and not plugin.startswith("#") and plugin not in ("FalloutNV.esm", generate.PLUGIN):
            call([raul, "plugins", "disable", plugin, "--instance", instance])
    return data, instance


def run_windowed(raul, instance, places, folder, env, timeout):
    """The same scene through `raul run`, the way a player starts the game: in a real window."""
    # A game that is just closing gets some time; one that stays is somebody's and is left alone.
    for _ in range(30):
        if subprocess.run(["pgrep", "-f", "--", "--play-mode"], capture_output=True).returncode:
            break
        time.sleep(1)
    else:
        sys.exit("a game is already running; close it first")
    env = env | {"NV_SCENE": str(places), "NV_SCENE_SOAK_FRAMES": str(LAST + 100)}
    env |= {"NV_THREADS": "real", "NV_SOUND_BACKEND": "null"}
    if "NV_RESOLUTION" not in env:
        env["NV_RESOLUTION"] = "1280x720"
    said = call([raul, "run", "nv-rs", "--instance", instance], env=env, cwd=folder)
    (folder / "out.txt").write_text(said)
    started = re.search(r"\(pid (\d+)\)", said)
    log = re.search(r"output goes to (.+)", said)
    if not started or not log:
        sys.exit(f"raul run did not say what it started:\n{said}")
    pid, end = int(started[1]), time.monotonic() + timeout
    status = 0
    while running(pid):
        if time.monotonic() > end:
            os.kill(pid, 15)  # the game this run started, and no other
            status = 124
            break
        time.sleep(1)
    (folder / "scene").mkdir(exist_ok=True)
    shutil.copy(log[1].strip(), folder / "scene" / "game.log")
    return status


def running(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def play(raul, data, instance, place, folder, settings, args):
    shutil.rmtree(folder, ignore_errors=True)
    shots = folder / "shots"
    shots.mkdir(parents=True)
    head, *each = (data / "places.toml").read_text().split("[[place]]")
    chosen = next(p for p in each if f'name = "{place}"' in p)
    places = folder / "places.toml"
    places.write_text(head + "[[place]]" + chosen)
    env = os.environ | {
        # What a player has. The engine takes a scene run for a test, whose defaults are the
        # vanilla preset and no render thread.
        "NV_PRESET": "fixes",
        "NV_RENDER_THREAD": "1",
        "NV_SCENE_FREEZE": "0",
        "NV_SCENE_REALTIME": "1",
        "NV_FRAME_LIMIT": str(FPS),
        "NV_SHOT": f"{shots},0",
        "NV_SHOT_FRAMES": "{}-{}".format(*SHOTS),
        "NV_MOVE_KEYS": MOVES,
        "RUST_LOG": "info",
    }
    env |= settings
    words = [raul, "scene", "soak", "--places", places, "--frames", LAST + 100]
    words += ["--instance", instance, "--out", folder / "scene"]
    if args.window:
        status = run_windowed(raul, instance, places, folder, env, args.timeout)
    else:
        with open(folder / "out.txt", "w") as log:
            status = subprocess.run(
                [str(w) for w in words], env=env, cwd=folder, stdout=log, stderr=log, timeout=args.timeout
            ).returncode
    # In a window the engine also saves what the window got: the same picture, at the display's size.
    for copy in shots.glob("wgpu-window-*.bmp"):
        copy.unlink()
    result = measure.measure(shots, [name for name, _, _ in generate.FIXTURES])
    if status:
        result |= {"verdict": "INVALID", "why": f"the scene run ended with status {status}, see out.txt"}
    if not args.keep and result["verdict"] != "INVALID":
        kept = measure.worth_keeping(result)
        for path in shots.glob("*.bmp"):
            if int(path.stem.rsplit("-", 1)[1]) not in kept:
                path.unlink()
    used = engine_lines(folder)
    if env["NV_RENDER_THREAD"] == "1" and not used["render_thread"]:
        result |= {"verdict": "INVALID", "why": "the render thread was asked for and did not start"}
    result |= {"place": place, "settings": settings, "engine": used}
    (folder / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def engine_lines(folder):
    """What the engine says it really used: a setting in the environment is only a wish."""
    text = "".join(p.read_text(errors="replace") for p in (folder / "scene").rglob("*.log"))
    return {
        "preset": next(iter(re.findall(r"Preset (\w+)", text)), None),
        "threads": next(iter(re.findall(r"threads: (\w+)", text)), None),
        "render_thread": "the render thread is on" in text,
        "culling_splits": max(map(int, re.findall(r"NV_PAR_RENDER: (\d+) splits", text)), default=0),
    }


def report(label, result):
    read = f"{result['readable']}/{result['pictures']} pictures readable"
    print(f"{label}: {result['verdict']}  ({read}, "
          f"view moved {result.get('travel_px')} px, {len(result['lost_pictures'])} with a lost box)")
    print(f"  engine: {result['engine']}")
    if "why" in result:
        print(f"  {result['why']}")
        return
    for name, f in result["fixtures"].items():
        print(f"  {name:26} worst {f['worst_px']:6.2f} px  bad pictures {f['bad_pictures']:3}  frame {f['worst_frame']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raul", required=True, type=pathlib.Path, help="a raul built with the engine")
    parser.add_argument("--base", required=True, type=pathlib.Path, help="the game folder")
    parser.add_argument("--out", required=True, type=pathlib.Path, help="a folder for this bench only")
    parser.add_argument("--name", default="default", help="the name of this run's results")
    parser.add_argument("--place", choices=("room", "world"), action="append")
    parser.add_argument("--set", action="append", default=[], metavar="NV_X=VALUE", help="an engine switch")
    parser.add_argument("--window", action="store_true", help="in a real window, as a player has it")
    parser.add_argument("--keep", action="store_true", help="keep every picture (some 2 GB a place)")
    parser.add_argument("--timeout", type=int, default=240)
    args = parser.parse_args()
    settings = dict(item.split("=", 1) for item in args.set)
    raul, out = args.raul.resolve(), args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    data, instance = make_instance(raul, args.base.resolve(), out)
    verdicts = []
    for place in args.place or ("room", "world"):
        folder = out / "runs" / args.name / place
        result = play(raul, data, instance, place, folder, settings, args)
        report(f"{args.name}/{place}", result)
        verdicts.append(result["verdict"])
    sys.exit(2 if "INVALID" in verdicts else 1 if "FAULT" in verdicts else 0)


if __name__ == "__main__":
    main()
