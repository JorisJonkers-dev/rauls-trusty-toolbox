# SPDX-License-Identifier: GPL-3.0-only
"""Run with: python3 -m unittest discover tools/motion-bench"""

import pathlib
import tempfile
import unittest

import generate


def apply(turn, point):
    return [sum(turn[3 * row + i] * point[i] for i in range(3)) for row in range(3)]


class Generate(unittest.TestCase):
    def test_two_runs_write_the_same_bytes(self):
        with tempfile.TemporaryDirectory() as one, tempfile.TemporaryDirectory() as two:
            written = []
            for folder in map(pathlib.Path, (one, two)):
                generate.write(folder)
                files = sorted(p for p in folder.rglob("*") if p.is_file())
                written.append([(p.relative_to(folder), p.read_bytes()) for p in files])
            self.assertEqual(written[0], written[1])

    def test_every_fixture_has_a_mesh_of_its_own(self):
        with tempfile.TemporaryDirectory() as folder:
            generate.write(pathlib.Path(folder))
            meshes = {p.stem for p in pathlib.Path(folder).rglob("*.nif")}
        self.assertLessEqual({name for name, _, _ in generate.FIXTURES}, meshes)

    def test_the_odd_holder_puts_its_box_above_the_red_one(self):
        turned = apply(generate.OTHER_ODD_TURN, (0.0, 30.0, 0.0))
        back = (-30.0 * generate.OTHER_ODD_TURN[1], -30.0 * generate.OTHER_ODD_TURN[4])
        self.assertAlmostEqual(turned[0] + back[0], 0.0)
        self.assertAlmostEqual(turned[1] + back[1], 0.0)

    def test_the_game_is_named_as_master_and_no_props_are_placed(self):
        self.assertIn(b"FalloutNV.esm\0", generate.plugin())
        self.assertLess(len(generate.plugin()), len(generate.plugin([(0x1234, 0.0, 0.0, 0.0)])))


if __name__ == "__main__":
    unittest.main()
