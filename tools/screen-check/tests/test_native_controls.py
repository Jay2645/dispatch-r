"""Tests that the screen check accepts a browser's built-in radio buttons, checkboxes, and sliders."""

import unittest

from run_tool import QUICK_RUN, needs, of_check, run_tool

PAGE = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
    "body {margin: 20px; font: 18px sans-serif} input {width: 44px; height: 44px; %s}</style></head><body><main>"
    '<h1>T</h1><label><input type="%s" data-control="theme"> Dark</label></main></body></html>'
)
TYPES = ("radio", "checkbox", "range")
NO_LOOK = "appearance: none; border: 0; background: none"


def reported(check, css, kind):
    """Builds a page around one input, runs the screen check on that page, and returns the check's output."""
    lines = run_tool(PAGE % (css, kind), *QUICK_RUN, "--widths", "412", "--looks", "a", "--checks", check)
    return of_check(lines, check)


class NativeControls(unittest.TestCase):
    def test_a_control_with_the_built_in_look_does_not_look_like_plain_text(self):
        for kind in TYPES:
            with self.subTest(kind):
                self.assertEqual(reported("affordance", "", kind), [])

    def test_a_control_without_the_built_in_look_is_reported(self):
        self.assertEqual(len(reported("affordance", NO_LOOK, "radio")), 1)

    @needs("forced-colors")
    def test_only_the_built_in_look_counts_as_a_boundary_in_forced_colors(self):
        self.assertEqual(reported("forced-colors", "", "radio"), [])
        self.assertEqual(len(reported("forced-colors", NO_LOOK, "radio")), 1)


if __name__ == "__main__":
    unittest.main()
