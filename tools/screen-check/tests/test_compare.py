"""The comparisons across pages, with no browser: which style is the standard the others are judged by.

python -m unittest discover tools/screen-check/tests
"""

import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from screencheck.compare import check_components, common_style, style_differences
from screencheck.report import Report

BASE = {"fontSize": 14, "fontWeight": "700", "color": "rgb(0, 0, 0)"}
ODD = {**BASE, "fontWeight": "400"}


class CheckComponents(unittest.TestCase):
    def run_with(self, items):
        run = SimpleNamespace(components={("light", "real", "412", "chip:default@wall"): items}, report=Report([], []))
        check_components(run)
        return run.report.lines()

    def test_a_single_instance_has_nothing_to_compare_with(self):
        self.assertEqual(self.run_with([("shell", ODD, "chip")]), [])

    def test_two_that_differ_are_compared_with_the_first_seen(self):
        lines = self.run_with([("shell", BASE, "a"), ("inventory", ODD, "b")])
        self.assertEqual(len(lines), 1)
        self.assertIn("the first seen", lines[0])

    def test_a_minority_is_named_against_the_majority(self):
        lines = self.run_with([("shell", ODD, "scene"), ("shell", BASE, "side"), ("inventory", BASE, "side")])
        self.assertEqual(len(lines), 1)
        self.assertIn("most others", lines[0])


class CommonStyle(unittest.TestCase):
    def test_the_style_most_items_share_is_the_standard_whatever_came_first(self):
        items = [("shell", ODD, "scene"), ("shell", BASE, "side"), ("inventory", BASE, "side")]
        page, style, count = common_style(items)
        self.assertEqual(count, 2)
        self.assertEqual(style, BASE)
        self.assertEqual(page, "shell")

    def test_sizes_within_two_pixels_count_as_the_same(self):
        self.assertEqual(style_differences(BASE, {**BASE, "fontSize": 15}), [])
        self.assertEqual(style_differences(BASE, {**BASE, "fontSize": 18}), ["fontSize"])

    def test_a_tie_goes_to_the_earliest(self):
        _, style, count = common_style([("a", BASE, ""), ("b", ODD, "")])
        self.assertEqual(count, 1)
        self.assertEqual(style, BASE)


if __name__ == "__main__":
    unittest.main()
