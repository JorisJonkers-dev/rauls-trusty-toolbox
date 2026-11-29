# SPDX-License-Identifier: GPL-3.0-only
"""Run with: python3 -m unittest discover tools/motion-bench"""

import struct
import unittest

import measure

NAMES = ["a", "b", "c"]


def picture(dx=0, dy=0, shift=None, boxes=True, light=1.0, glow=False):
    """A 24-bit picture of three fixtures moved by (dx, dy); `shift` is (fixture, x, y) of one green box."""
    width, height = 400, 200
    pixels = [bytearray(width * 3) for _ in range(height)]

    def box(x, y, colour):
        for row in range(y, y + 30):
            pixels[row][x * 3 : (x + 30) * 3] = bytes(int(c * light) for c in colour) * 30

    if glow:
        # Bright but washed out, from the first green box to the last.
        for row in range(76 + dy, 106 + dy):
            pixels[row][(80 + dx) * 3 : (270 + dx) * 3] = bytes((115, 250, 115)) * 190
    for i in range(3 if boxes else 0):
        x, y = 80 + 80 * i + dx, 110 + dy
        box(x, y, (10, 10, 230))
        across, up = shift[1:] if shift and shift[0] == i else (0, 0)
        box(x + across, y - 34 + up, (10, 230, 10))
    head = b"BM" + struct.pack("<IHHI", 0, 0, 0, 54) + struct.pack("<IiiHH6I", 40, width, height, 1, 24, *[0] * 6)
    return head + b"".join(bytes(row) for row in reversed(pixels))


def judged(*pictures):
    return measure.judge([(n, *measure.find(p)) for n, p in enumerate(pictures)], NAMES)


class Measure(unittest.TestCase):
    def test_boxes_that_stay_together_while_the_view_moves_are_ok(self):
        self.assertEqual(judged(picture(), picture(40), picture(0, 20))["verdict"], "OK")

    def test_a_box_that_moves_sideways_is_a_fault_of_its_fixture_only(self):
        result = judged(picture(), picture(40, 0, (1, 8, 0)), picture(0, 20))
        self.assertEqual(result["verdict"], "FAULT")
        self.assertEqual([result["fixtures"][n]["bad_pictures"] for n in NAMES], [0, 1, 0])

    def test_a_box_that_moves_up_is_a_fault(self):
        result = judged(picture(), picture(40), picture(0, 20, (2, 0, -8)))
        self.assertEqual(result["fixtures"]["c"]["bad_pictures"], 1)

    def test_a_box_that_lands_on_its_neighbour_is_a_fault(self):
        result = judged(picture(), picture(40, 0, (0, 70, 0)), picture(0, 20))
        self.assertEqual((result["verdict"], result["lost_pictures"]), ("FAULT", [1]))

    def test_a_dark_scene_is_read_like_a_bright_one(self):
        dark = [picture(light=0.35), picture(40, light=0.35), picture(0, 20, light=0.35)]
        self.assertEqual(judged(*dark)["verdict"], "OK")

    def test_glow_between_two_boxes_does_not_join_them(self):
        glowing = [picture(glow=True), picture(40, glow=True), picture(0, 20, glow=True)]
        self.assertEqual(judged(*glowing)["verdict"], "OK")

    def test_a_view_that_never_jumped_is_invalid(self):
        self.assertEqual(judged(picture(), picture(40))["verdict"], "INVALID")

    def test_a_view_that_never_strafed_is_invalid(self):
        self.assertEqual(judged(picture(), picture(0, 20))["verdict"], "INVALID")

    def test_pictures_without_boxes_are_invalid(self):
        self.assertEqual(judged(picture(boxes=False), picture(boxes=False))["verdict"], "INVALID")

    def test_no_pictures_are_invalid(self):
        self.assertEqual(judged()["verdict"], "INVALID")


if __name__ == "__main__":
    unittest.main()
