#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Writes the motion bench's Data folder: a plugin, meshes and textures, all made here.

Every fixture is a red "anchor" box with a green "attached" box above it. All fixtures look the
same; they differ only in how the mesh places the green box. So a green box that leaves its red
box on screen is a drawing fault, and the fixture's name says which kind of placement has it.

Nothing is copied from the game. The plugin names FalloutNV.esm as its master for the climate and
the water form, by form id.

usage: generate.py <output folder>
"""

import math
import pathlib
import struct
import sys

PLUGIN = "MotionBench.esp"
WORLD = "MotionBenchWorld"
CELL = "MotionBenchRoom"
SPACING = 80.0
# Grey boxes behind the row: enough children in one cell for the engine to share out its culling
# walk (NV_PAR_RENDER splits a node of 16 and more).
CROWD = (12, 8)
# The row of fixtures, and where the player stands to look at it (heading 0 is +y).
ROW = (2048.0, 2650.0, 0.0)
STAND = (2048.0, 1750.0, 0.0)

IDENTITY = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0)
QUARTER_TURN = (0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0)


def turn(degrees):
    """A turn about the vertical axis. Its values have no short binary form, unlike a quarter turn's."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return (c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0)


# An engine cache keyed or hashed on a transform's bits can treat 0 and 1 unlike any other value, so
# the fixtures need both kinds. Two angles, so the two fixtures' transforms differ.
ODD_TURN = turn(37.0)
OTHER_ODD_TURN = turn(23.0)
HAVOK = 1.0 / 7.0  # Havok units in a game unit, near enough for a floor and a box
HALF = 20.0  # half a box's edge
UP = 65.0  # the green box's centre above the fixture's origin (the red box's is HALF)

# name, how the green box is placed, collision ("", "fixed" or "moving")
FIXTURES = [
    ("baked", "baked", ""),  # the control: both boxes' positions are in their vertices
    ("shape-offset", "offset", ""),
    ("shape-offset-turn", "turn", ""),
    ("shape-scale", "scale", ""),
    ("node-offset", "node", ""),
    ("node-turn-shape-offset", "nested", ""),
    ("strips-offset-turn", "strips", ""),
    ("offset-turn-fixed-body", "turn", "fixed"),
    ("offset-turn-moving-body", "turn", "moving"),
    ("nested-fixed-body", "nested", "fixed"),
    ("nested-strips-fixed-body", "nested-strips", "fixed"),
    ("shape-odd-turn", "odd", ""),
    ("node-odd-turn", "nested-odd", ""),
]


# Meshes -------------------------------------------------------------------------------------


class Nif:
    """A 20.2.0.7 file (user version 11, 34): blocks in order, block 0 the root."""

    def __init__(self):
        self.blocks, self.strings = [], []

    def text(self, value):
        if value not in self.strings:
            self.strings.append(value)
        return self.strings.index(value)

    def add(self, kind, data=b""):
        self.blocks.append([kind, data])
        return len(self.blocks) - 1

    def build(self):
        kinds = list(dict.fromkeys(kind for kind, _ in self.blocks))
        out = b"Gamebryo File Format, Version 20.2.0.7\n"
        out += struct.pack("<IBIII", 0x14020007, 1, 11, len(self.blocks), 34)
        out += b"\x01\x00" * 3  # author, process and export script: empty
        out += struct.pack("<H", len(kinds))
        for kind in kinds:
            out += sized(kind)
        out += b"".join(struct.pack("<H", kinds.index(kind)) for kind, _ in self.blocks)
        out += b"".join(struct.pack("<I", len(data)) for _, data in self.blocks)
        longest = max((len(s) for s in self.strings), default=0)
        out += struct.pack("<II", len(self.strings), longest)
        for value in self.strings:
            out += sized(value)
        out += struct.pack("<I", 0)  # groups
        out += b"".join(data for _, data in self.blocks)
        return out + struct.pack("<Ii", 1, 0)  # one root: block 0


def sized(value):
    raw = value.encode("cp1252")
    return struct.pack("<I", len(raw)) + raw


def av_object(name, move, turn, scale, properties=(), collision=-1, extra=()):
    out = struct.pack("<iI", name, len(extra)) + struct.pack(f"<{len(extra)}i", *extra)
    out += struct.pack("<iI", -1, 0x0008000E)
    out += struct.pack("<3f9ff", *move, *turn, scale)
    out += struct.pack("<I", len(properties)) + struct.pack(f"<{len(properties)}i", *properties)
    return out + struct.pack("<i", collision)


def node(name, move, turn, children, collision=-1, extra=()):
    out = av_object(name, move, turn, 1.0, (), collision, extra)
    out += struct.pack("<I", len(children)) + struct.pack(f"<{len(children)}i", *children)
    return out + struct.pack("<I", 0)  # effects


def box_data(centre, half, tile=1.0):
    """NiTriShapeData of a box: four vertices a face, with tangents for the normal map."""
    points, normals, tangents, bitangents, uvs, faces = [], [], [], [], [], []
    for axis in range(3):
        for sign in (1.0, -1.0):
            n = [0.0] * 3
            n[axis] = sign
            t = [0.0] * 3
            t[(axis + 1) % 3] = 1.0
            b = [
                n[1] * t[2] - n[2] * t[1],
                n[2] * t[0] - n[0] * t[2],
                n[0] * t[1] - n[1] * t[0],
            ]
            first = len(points)
            for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                points.append([centre[i] + half[i] * (n[i] + u * t[i] + v * b[i]) for i in range(3)])
                normals.append(n)
                tangents.append(t)
                bitangents.append(b)
                uvs.append(((u + 1) / 2 * tile, (v + 1) / 2 * tile))
            faces += [(first, first + 1, first + 2), (first, first + 2, first + 3)]
    flat = lambda rows: b"".join(struct.pack(f"<{len(r)}f", *r) for r in rows)
    out = struct.pack("<iHBBB", 0, len(points), 0, 0, 1) + flat(points)
    out += struct.pack("<HB", 0x1001, 1) + flat(normals) + flat(tangents) + flat(bitangents)
    out += struct.pack("<3ff", *centre, math.sqrt(sum(h * h for h in half)))
    out += struct.pack("<B", 0) + flat(uvs)
    out += struct.pack("<Hi", 0x4000, -1)
    out += struct.pack("<HIB", len(faces), 3 * len(faces), 1)
    out += b"".join(struct.pack("<3H", *face) for face in faces)
    return out + struct.pack("<H", 0)


def as_strips(data):
    """The same box as NiTriStripsData: one strip of four points a face."""
    tail = 2 + 4 + 1 + 12 * 6 + 2  # what NiTriShapeData has after the shared part
    strips = [(4 * f + 1, 4 * f + 2, 4 * f, 4 * f + 3) for f in range(6)]
    out = data[:-tail] + struct.pack("<HH", 12, len(strips))
    out += struct.pack("<6H", *[4] * 6) + b"\x01"
    return out + b"".join(struct.pack("<4H", *strip) for strip in strips)


def shape(nif, name, texture, data, move=(0.0, 0.0, 0.0), turn=IDENTITY, scale=1.0, strips=False):
    textures = [f"textures\\motionbench\\{texture}.dds", "textures\\motionbench\\flat_n.dds"]
    texture_set = nif.add(
        "BSShaderTextureSet",
        struct.pack("<I", 6) + b"".join(sized(t) for t in textures + [""] * 4),
    )
    lighting = nif.add(
        "BSShaderPPLightingProperty",
        struct.pack("<iIiHIIIfIifIff", -1, 0, -1, 1, 1, 0x82000101, 1, 1.0, 3, texture_set, 0.0, 0, 4.0, 1.0),
    )
    # Some emission, so a box in shadow keeps its hue.
    material = nif.add(
        "NiMaterialProperty",
        struct.pack("<iIi3f3f3f", -1, 0, -1, 0, 0, 0, 0.5, 0.5, 0.5, 10.0, 1.0, 1.0),
    )
    mesh = nif.add(*(("NiTriStripsData", as_strips(data)) if strips else ("NiTriShapeData", data)))
    body = av_object(nif.text(name), move, turn, scale, (material, lighting))
    kind = "NiTriStrips" if strips else "NiTriShape"
    return nif.add(kind, body + struct.pack("<iiIiB", mesh, -1, 0, 0, 0))


def box_collision(nif, centre, half, moving):
    """A box body on the root: fixed (layer 1) or a loose item (layer 4)."""
    box = nif.add(
        "bhkBoxShape",
        struct.pack("<If8x3ff", 5, 0.1, *(h * HAVOK for h in half), min(half) * HAVOK),
    )
    layer = 4 if moving else 1
    mass = 10.0 if moving else 0.0
    edge = [2 * h * HAVOK for h in half]
    inertia = [0.0] * 12
    for i in range(3):
        j, k = (i + 1) % 3, (i + 2) % 3
        inertia[5 * i] = mass / 12.0 * (edge[j] ** 2 + edge[k] ** 2)
    out = struct.pack("<iBBH", box, layer, 0, 0)
    out += struct.pack("<I", 0) + struct.pack("<B3x", 1)  # unused, broad phase: an entity
    out += struct.pack("<III", 0, 0, 0x80000000)  # the property entry, as the format has it
    out += struct.pack("<BBH", 1, 0, 0xFFFF)  # response: simple contact; callback delay
    out += struct.pack("<I", 0) + struct.pack("<BBHI", layer, 0, 0, 0)
    out += struct.pack("<BBHI", 1, 0, 0xFFFF, 0)
    out += struct.pack("<4f", *(c * HAVOK for c in centre), 0.0)
    out += struct.pack("<4f", 0.0, 0.0, 0.0, 1.0)
    out += struct.pack("<8f", *[0.0] * 8)  # velocities
    out += struct.pack("<12f", *inertia)
    out += struct.pack("<4f", *[0.0] * 4)  # the centre of mass
    out += struct.pack("<f", mass)
    out += struct.pack("<4f", 0.1, 0.05, 0.5, 0.15)  # damping (two), friction, restitution
    out += struct.pack("<3f", 1068.0, 31.57, 0.15)  # speed limits, penetration
    # motion system, deactivator, solver deactivation, quality
    out += struct.pack("<4B", *((3, 2, 2, 4) if moving else (7, 1, 1, 1)))
    out += bytes(12) + struct.pack("<II", 0, 0)  # unused, constraints, flags
    if len(out) != 236:
        raise AssertionError(f"a rigid body is 236 bytes, this one is {len(out)}")
    body = nif.add("bhkRigidBodyT", out)
    return nif.add("bhkCollisionObject", struct.pack("<iHi", 0, 1, body))


def finish(nif, name, children, collision=-1):
    extra = ()
    if collision >= 0:
        extra = (nif.add("BSXFlags", struct.pack("<iI", nif.text("BSX"), 2)),)
    nif.blocks[0][1] = node(nif.text(name), (0, 0, 0), IDENTITY, children, collision, extra)
    return nif.build()


def fixture(name, placing, body):
    nif = Nif()
    nif.add("BSFadeNode")
    cube = (HALF, HALF, HALF)
    here = (0.0, 0.0, 0.0)
    up = (0.0, 0.0, UP)
    anchor = shape(nif, "Anchor", "anchor", box_data((0.0, 0.0, HALF), cube))
    if placing == "baked":
        attached = shape(nif, "Attached", "attached", box_data(up, cube))
    elif placing == "offset":
        attached = shape(nif, "Attached", "attached", box_data(here, cube), up)
    elif placing == "turn":
        attached = shape(nif, "Attached", "attached", box_data(here, cube), up, QUARTER_TURN)
    elif placing == "odd":
        attached = shape(nif, "Attached", "attached", box_data(here, cube), up, ODD_TURN)
    elif placing == "nested-odd":
        # As "nested", at an odd angle: the holder is where the turned offset ends up at `up`.
        inner = shape(nif, "Attached", "attached", box_data(here, cube), (0.0, 30.0, 0.0))
        back = (-30.0 * OTHER_ODD_TURN[1], -30.0 * OTHER_ODD_TURN[4], UP)
        attached = nif.add("NiNode", node(nif.text("Holder"), back, OTHER_ODD_TURN, [inner]))
    elif placing == "strips":
        attached = shape(
            nif, "Attached", "attached", box_data(here, cube), up, QUARTER_TURN, strips=True
        )
    elif placing == "scale":
        big = tuple(2 * h for h in cube)
        attached = shape(nif, "Attached", "attached", box_data(here, big), up, IDENTITY, 0.5)
    elif placing == "node":
        inner = shape(nif, "Attached", "attached", box_data(here, cube))
        attached = nif.add("NiNode", node(nif.text("Holder"), up, IDENTITY, [inner]))
    elif placing in ("nested", "nested-strips"):
        # The holder is off to one side and turned; the shape's own offset brings it back.
        inner = shape(
            nif,
            "Attached",
            "attached",
            box_data(here, cube),
            (0.0, 30.0, 0.0),
            strips=placing == "nested-strips",
        )
        holder = node(nif.text("Holder"), (30.0, 0.0, UP), QUARTER_TURN, [inner])
        attached = nif.add("NiNode", holder)
    else:
        raise ValueError(placing)
    collision = -1
    if body:
        middle = (UP + HALF) / 2
        collision = box_collision(nif, (0, 0, middle), (HALF, HALF, middle), body == "moving")
    return finish(nif, name, [anchor, attached], collision)


def filler():
    """A grey box with a part of its own offset; the measuring leaves grey out."""
    nif = Nif()
    nif.add("BSFadeNode")
    cube = (10.0, 10.0, 10.0)
    low = shape(nif, "Low", "ground", box_data((0.0, 0.0, 10.0), cube))
    high = shape(nif, "High", "ground", box_data((0.0, 0.0, 0.0), cube), (0.0, 0.0, 32.0), QUARTER_TURN)
    return finish(nif, "filler", [low, high])


def slab(name, half):
    """A floor for the room: its top is at z 0."""
    nif = Nif()
    nif.add("BSFadeNode")
    centre = (0.0, 0.0, -half[2])
    top = shape(nif, "Slab", "ground", box_data(centre, half, 16.0))
    return finish(nif, name, [top], box_collision(nif, centre, half, False))


def dds(rgb, size=16):
    """An uncompressed 32-bit texture of one colour, with every mip level."""
    levels = size.bit_length()
    head = struct.pack("<4s7I44x", b"DDS ", 124, 0x2100F, size, size, size * 4, 0, levels)
    head += struct.pack("<8I", 32, 0x41, 0, 32, 0xFF0000, 0xFF00, 0xFF, 0xFF000000)
    head += struct.pack("<5I", 0x401008, 0, 0, 0, 0)
    pixel = bytes((rgb[2], rgb[1], rgb[0], 255))
    return head + b"".join(pixel * max(1, size >> n) ** 2 for n in range(levels))


# The plugin ---------------------------------------------------------------------------------


def sub(kind, data):
    return kind.encode() + struct.pack("<H", len(data)) + data


def zstring(value):
    return value.encode("cp1252") + b"\0"


def record(kind, form, *parts, flags=0):
    data = b"".join(parts)
    return kind.encode() + struct.pack("<IIIIHH", len(data), flags, form, 0, 15, 0) + data


def group(kind, label, *parts):
    data = b"".join(parts)
    return b"GRUP" + struct.pack("<I4siII", 24 + len(data), label, kind, 0, 0) + data


def form_label(form):
    return struct.pack("<I", form)


def grid_label(y, x):
    return struct.pack("<hh", y, x)


def base(kind, form, name, bounds):
    parts = [
        sub("EDID", zstring("MB" + name.replace("-", ""))),
        sub("OBND", struct.pack("<6h", *bounds)),
    ]
    if kind == "MISC":
        parts.append(sub("FULL", zstring(name)))
    parts.append(sub("MODL", zstring(f"motionbench\\{name}.nif")))
    if kind == "MISC":
        parts.append(sub("DATA", struct.pack("<if", 0, 10.0)))
    return record(kind, form, *parts)


def refr(form, target, at):
    return record("REFR", form, sub("NAME", form_label(target)), sub("DATA", struct.pack("<6f", *at, 0, 0, 0)))


def plugin(props=()):
    """`props` is [(form id in FalloutNV.esm, x, y, z)], put in the room. It is for comparing with the
    game's own objects: the files stay in the game's folder, only their form ids are named.
    """
    ids = iter(range(0x01000800, 0x01010000))
    new = lambda: next(ids)
    bases, statics, items = [], [], []
    for name, _, body in FIXTURES:
        form = new()
        bases.append(form)
        kind, into = ("MISC", items) if body == "moving" else ("STAT", statics)
        into.append(base(kind, form, name, (-20, -20, 0, 20, 20, 85)))
    floor = new()
    statics.append(base("STAT", floor, "floor", (-2048, -2048, -32, 2048, 2048, 0)))
    crowd = new()
    statics.append(base("STAT", crowd, "filler", (-10, -10, 0, 10, 10, 42)))

    # Point lights before the row, so its objects are drawn in light passes too. They are dim: bright
    # ones wash the colours out.
    lamp = new()
    lights = record(
        "LIGH",
        lamp,
        sub("EDID", zstring("MBLight")),
        sub("OBND", bytes(12)),
        sub("DATA", struct.pack("<iIIIffIf", -1, 500, 0x00202020, 0, 1.0, 90.0, 0, 0.0)),
        sub("FNAM", struct.pack("<f", 1.0)),
    )

    def row():
        out = []
        for i, form in enumerate(bases):
            x = ROW[0] + (i - (len(bases) - 1) / 2) * SPACING
            out.append(refr(new(), form, (x, ROW[1], ROW[2])))
        for x in (-250.0, 0.0, 250.0):
            out.append(refr(new(), lamp, (ROW[0] + x, ROW[1] - 160.0, 140.0)))
        across, deep = CROWD
        for i in range(across * deep):
            x = ROW[0] + (i % across - (across - 1) / 2) * 60.0
            out.append(refr(new(), crowd, (x, ROW[1] + 200.0 + i // across * 60.0, ROW[2])))
        return out

    # The room: flat white ambient light, no fog, the floor under the row.
    room = new()
    light = struct.pack("<3I2f2i3f", 0xB0B0B0, 0x303030, 0, 0.0, 0.0, 0, 0, 1.0, 0.0, 1.0)
    room_record = record(
        "CELL",
        room,
        sub("EDID", zstring(CELL)),
        sub("FULL", zstring(CELL)),
        sub("DATA", b"\x01"),
        sub("XCLL", light),
        sub("LTMP", form_label(0)),
        sub("LNAM", form_label(0)),
    )
    inside = [refr(new(), floor, (2048.0, 2048.0, 0.0))] + row()
    inside += [refr(new(), form, at) for form, *at in props]
    number = room & 0xFFFFFF
    cells = group(
        2,
        struct.pack("<i", number % 10),
        group(
            3,
            struct.pack("<i", number // 10 % 10),
            room_record,
            group(6, form_label(room), group(9, form_label(room), *inside)),
        ),
    )

    # The world: 7 by 7 flat cells, the same row in cell (0, 0).
    world = new()
    world_record = record(
        "WRLD",
        world,
        sub("EDID", zstring(WORLD)),
        sub("FULL", zstring(WORLD)),
        sub("CNAM", form_label(0x00017907)),
        sub("NAM2", form_label(0x18)),
        sub("NAM3", form_label(0x18)),
        sub("NAM4", struct.pack("<f", -14000.0)),
        sub("DNAM", struct.pack("<2f", -2048.0, -14000.0)),
        sub("MNAM", bytes(16)),
        sub("ONAM", struct.pack("<3f", 1.0, 0.0, 0.0)),
        sub("DATA", b"\x01"),
        sub("NAM0", struct.pack("<2f", -12288.0, -12288.0)),
        sub("NAM9", struct.pack("<2f", 16384.0, 16384.0)),
        sub("NNAM", b"\0"),
        sub("XNAM", b"\0"),
    )
    blocks = {}
    for y in range(-3, 4):
        for x in range(-3, 4):
            cell = new()
            land = record(
                "LAND",
                new(),
                sub("DATA", struct.pack("<I", 0x1F)),
                sub("VNML", b"\x00\x00\x7f" * 33 * 33),
                sub("VHGT", struct.pack("<f", 0.0) + bytes(33 * 33 + 3)),
            )
            inside = [land] + (row() if (x, y) == (0, 0) else [])
            cell_record = record(
                "CELL",
                cell,
                sub("EDID", zstring(f"MotionBench{x + 3}{y + 3}")),
                sub("DATA", b"\x00"),
                sub("XCLC", struct.pack("<iiI", x, y, 0)),
            )
            children = group(6, form_label(cell), group(9, form_label(cell), *inside))
            small = blocks.setdefault((y >> 5, x >> 5), {})
            small.setdefault((y >> 3, x >> 3), []).extend((cell_record, children))
    exterior = [
        group(4, grid_label(*block), *(group(5, grid_label(*at), *cell) for at, cell in small.items()))
        for block, small in blocks.items()
    ]

    body = b"".join(
        (
            group(0, b"STAT", *statics),
            group(0, b"MISC", *items),
            group(0, b"LIGH", lights),
            group(0, b"CELL", cells),
            group(0, b"WRLD", world_record, group(1, form_label(world), *exterior)),
        )
    )
    header = record(
        "TES4",
        0,
        sub("HEDR", struct.pack("<fII", 1.34, count(body), next(ids) & 0xFFFFFF)),
        sub("CNAM", zstring("motion-bench")),
        sub("MAST", zstring("FalloutNV.esm")),
        sub("DATA", bytes(8)),
    )
    return header + body


def count(data):
    """Records and groups in `data`, what the header's HEDR holds."""
    total, at = 0, 0
    while at < len(data):
        size = struct.unpack_from("<I", data, at + 4)[0]
        total += 1
        if data[at : at + 4] == b"GRUP":
            total += count(data[at + 24 : at + size])
            at += size
        else:
            at += 24 + size
    if at != len(data):
        raise AssertionError("a record or group runs past its parent's end")
    return total


def places():
    out = "version = 1\n"
    for name, where in (("world", f'world = "{WORLD}"'), ("room", f'cell = "{CELL}"')):
        out += f'\n[[place]]\nname = "{name}"\n{where}\n'
        out += "x = {}\ny = {}\nz = {}\nheading = 0\npitch = 0\n".format(*STAND)
    return out


def write(root, props=()):
    meshes = root / "data" / "meshes" / "motionbench"
    textures = root / "data" / "textures" / "motionbench"
    for folder in (meshes, textures):
        folder.mkdir(parents=True, exist_ok=True)
    for name, placing, body in FIXTURES:
        (meshes / f"{name}.nif").write_bytes(fixture(name, placing, body))
    (meshes / "filler.nif").write_bytes(filler())
    (meshes / "floor.nif").write_bytes(slab("floor", (2048.0, 2048.0, 16.0)))
    colours = {
        "anchor": (230, 10, 10),
        "attached": (10, 230, 10),
        "ground": (90, 90, 90),
        "flat_n": (128, 128, 255),
    }
    for name, rgb in colours.items():
        (textures / f"{name}.dds").write_bytes(dds(rgb))
    (root / "data" / PLUGIN).write_bytes(plugin(props))
    (root / "places.toml").write_text(places())


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    write(pathlib.Path(sys.argv[1]))
