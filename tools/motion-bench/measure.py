#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Measures, in every picture of a motion bench run, whether each green box is still on its red box.

The fixtures stand in one row square to the view, and the script only strafes, walks and jumps (it
never turns). So in any one picture a green box is straight above its red box, and the gap between
the two is the same for every fixture. No camera position is needed, and every picture is judged
on its own.

A run proves nothing when the boxes can't be found or the player did not move: that is INVALID,
never a pass.
"""

import concurrent.futures
import pathlib
import statistics
import struct

STEP = 2  # every second pixel each way: half a box is still some 20 samples wide
TOLERANCE = 4.0  # pixels
DARKEST = 40  # of 255
MIN_TRAVEL_X = 30.0  # how far the red boxes must move on screen for the strafe ...
MIN_TRAVEL_Y = 8.0  # ... and for the jump
MIN_READABLE = 0.9  # the share of pictures in which every red box must be found


def read_bmp(data):
    """(width, height, rows top first) of an uncompressed 24 or 32 bit BMP; a row is (bytes, bytes a pixel)."""
    if data[:2] != b"BM":
        raise ValueError("not a BMP")
    start = struct.unpack_from("<I", data, 10)[0]
    width, height, _, bits = struct.unpack_from("<iiHH", data, 18)
    if bits not in (24, 32):
        raise ValueError(f"{bits} bits a pixel")
    size = bits // 8
    stride = (width * size + 3) // 4 * 4
    rows = [data[start + y * stride : start + y * stride + width * size] for y in range(abs(height))]
    if height > 0:
        rows.reverse()
    return width, abs(height), size, rows


def blobs(points, width):
    """Splits (x, y) samples into boxes at the empty columns between them; returns their centres."""
    columns = {}
    for x, y in points:
        columns.setdefault(x, []).append(y)
    groups, last = [], None
    for x in sorted(columns):
        if last is None or x - last > 2 * STEP:
            groups.append([])
        groups[-1] += [(x, y) for y in columns[x]]
        last = x
    big = [g for g in groups if len(g) >= 40]
    return [(statistics.fmean(x for x, _ in g), statistics.fmean(y for _, y in g)) for g in big]


def find(data):
    """The centres of the red and the green boxes, each from left to right."""
    width, height, size, rows = read_bmp(data)
    red, green = [], []
    for y in range(0, height, STEP):
        row = rows[y]
        for x in range(0, width, STEP):
            b, g, r = row[x * size], row[x * size + 1], row[x * size + 2]
            # Strong colours only: grey, white and the orange interface are left out.
            if r > DARKEST and r > 2.5 * g and r > 2.5 * b:
                red.append((x, y, r - max(g, b)))
            elif g > DARKEST and g > 2 * r and g > 2 * b:
                green.append((x, y, g - max(r, b)))
    return blobs(strongest(red), width), blobs(strongest(green), width)


def strongest(points):
    """The samples of the boxes themselves, whatever the light.

    The bloom around a box can be as bright as the box, but it is washed out. So the third value is
    how far the colour is from grey, not how bright it is.
    """
    if not points:
        return []
    # A box fills many samples, so this level is a box's own, not one odd pixel's.
    level = sorted(p[2] for p in points)[len(points) * 3 // 4]
    return [(x, y) for x, y, value in points if value > 0.75 * level]


def judge(frames, names):
    """`frames` is [(frame number, red centres, green centres)]; `names` the fixtures, left to right."""
    count = len(names)
    readable = [f for f in frames if len(f[1]) == count]
    result = {
        "pictures": len(frames),
        "readable": len(readable),
        "fixtures": {n: {"worst_px": 0.0, "bad_pictures": 0, "worst_frame": None} for n in names},
        "lost_pictures": [],
    }
    if not frames or len(readable) < MIN_READABLE * len(frames):
        return result | {"verdict": "INVALID", "why": "the red boxes were not found in enough pictures"}
    spans = [
        max(f[1][i][axis] for f in readable) - min(f[1][i][axis] for f in readable)
        for i, axis in ((0, 0), (0, 1))
    ]
    result["travel_px"] = [round(s, 1) for s in spans]
    if spans[0] < MIN_TRAVEL_X or spans[1] < MIN_TRAVEL_Y:
        return result | {"verdict": "INVALID", "why": "the view did not both strafe and jump"}
    for number, red, green in readable:
        if len(green) != count:
            # A green box off its place merges with a neighbour's, or leaves the picture.
            result["lost_pictures"].append(number)
            continue
        gaps = [(g[0] - r[0], r[1] - g[1]) for r, g in zip(red, green)]
        usual = statistics.median(gap[1] for gap in gaps)
        for name, (across, above) in zip(names, gaps):
            off = max(abs(across), abs(above - usual))
            entry = result["fixtures"][name]
            if off > entry["worst_px"]:
                entry["worst_px"], entry["worst_frame"] = round(off, 2), number
            entry["bad_pictures"] += off > TOLERANCE
    bad = result["lost_pictures"] or any(f["bad_pictures"] for f in result["fixtures"].values())
    return result | {"verdict": "FAULT" if bad else "OK"}


def measure(folder, names):
    paths = sorted(pathlib.Path(folder).glob("wgpu-frame-*.bmp"))
    with concurrent.futures.ProcessPoolExecutor() as pool:
        return judge(list(pool.map(find_in, paths)), names)


def find_in(path):
    return (int(path.stem.rsplit("-", 1)[1]), *find(path.read_bytes()))


def worth_keeping(result):
    """The frames that show what a result says: each fixture's worst, the first with a lost box, and
    the frames on either side of those.
    """
    shown = [f["worst_frame"] for f in result["fixtures"].values() if f["bad_pictures"]]
    shown += result["lost_pictures"][:3]
    return {n + d for n in shown for d in (-1, 0, 1)}
