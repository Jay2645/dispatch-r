"""Fixture tests for --baseline, --compare, and --sheet. Needs `npm ci --prefix tools/screen-check/lint`.

- [visual-diff] compares pictures with odiff (https://github.com/dmtrKovalenko/odiff).
- [aria-snapshot] compares ARIA snapshots from Playwright (https://playwright.dev/).
- The contact sheet comes from reg-cli (https://github.com/reg-viz/reg-cli).

python -m unittest discover tools/screen-check/tests
"""

import json
import tempfile
import unittest
from pathlib import Path

from run_tool import of_check, run_tool
from screencheck.sourcelint import BIN

PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>body {margin: 0; font: 18px sans-serif} .block {height: 300px; background: %s}</style></head><body><main><h1>Yard</h1>%s<div class="block"></div></main></body></html>'
BUTTONS = '<button data-control="go">Go</button><button data-control="stop">Stop</button>'
OPTIONS = (
    "--widths",
    "412",
    "--themes",
    "light",
    "--looks",
    "a",
    "--jobs",
    "1",
    "--checks",
    "visual-diff,aria-snapshot",
)


def compared(before, after, *extra):
    """The lines a --compare run on `after` prints, against a --baseline run on `before`, and the --sheet's reg.json."""
    with tempfile.TemporaryDirectory() as folder:
        baseline, sheet = Path(folder) / "baseline", Path(folder) / "sheet"
        run_tool(before, *OPTIONS, "--baseline", str(baseline))
        lines = run_tool(after, *OPTIONS, "--compare", str(baseline), "--sheet", str(sheet), *extra)
        report = json.loads((sheet / "reg.json").read_text(encoding="utf-8"))
        has_page = (sheet / "index.html").exists()
    return lines, report, has_page


@unittest.skipUnless(
    (BIN / "odiff").exists() and (BIN / "reg-cli").exists(), "run npm ci --prefix tools/screen-check/lint first"
)
class Baselines(unittest.TestCase):
    def test_the_same_page_matches_its_baseline(self):
        page = PAGE % ("#3a6", BUTTONS)
        lines, report, _ = compared(page, page)
        self.assertEqual(of_check(lines, "visual-diff") + of_check(lines, "aria-snapshot"), [])
        self.assertEqual(report["failedItems"], [])

    def test_a_block_in_another_color_is_a_pixel_change_shown_on_the_sheet(self):
        lines, report, has_page = compared(PAGE % ("#3a6", BUTTONS), PAGE % ("#c33", BUTTONS))
        self.assertTrue(any("pixels differ" in line for line in of_check(lines, "visual-diff")))
        self.assertEqual(of_check(lines, "aria-snapshot"), [])
        self.assertEqual(report["failedItems"], ["t/a-light-412-start.png"])
        self.assertTrue(has_page)

    def test_a_change_below_the_first_screen_is_seen_too(self):
        spacer = '<div style="height: 2000px"></div>'
        lines, _, _ = compared(PAGE % ("#3a6", spacer + BUTTONS), PAGE % ("#c33", spacer + BUTTONS))
        self.assertTrue(any("pixels differ" in line for line in of_check(lines, "visual-diff")))

    def test_one_small_button_in_another_color_is_seen_on_a_tall_page(self):
        tall = '<div style="height: 1200px"></div>'
        red = '<button data-control="go" style="width:48px;height:48px;background:#c00">Go</button>'
        grey = red.replace("#c00", "#888")
        lines, _, _ = compared(PAGE % ("#3a6", tall + red), PAGE % ("#3a6", tall + grey))
        self.assertTrue(of_check(lines, "visual-diff"), lines)

    def test_a_slightly_different_color_is_a_change(self):
        """The threshold odiff starts with would let a color token drift by a few shades; any change counts."""
        lines, _, _ = compared(PAGE % ("#3366aa", BUTTONS), PAGE % ("#336699", BUTTONS))
        self.assertTrue(of_check(lines, "visual-diff"), lines)

    def test_a_button_gone_is_a_change_in_the_accessibility_tree(self):
        lines, _, _ = compared(PAGE % ("#3a6", BUTTONS), PAGE % ("#3a6", '<button data-control="go">Go</button>'))
        found = of_check(lines, "aria-snapshot")
        self.assertEqual(len(found), 1)
        self.assertIn('- - button "Stop"', found[0])

    def test_a_button_added_is_a_change_too(self):
        lines, _, _ = compared(PAGE % ("#3a6", BUTTONS), PAGE % ("#3a6", BUTTONS + "<button>Back</button>"))
        self.assertTrue(any('+ - button "Back"' in line for line in of_check(lines, "aria-snapshot")))

    def test_a_view_with_no_baseline_is_said_so(self):
        with tempfile.TemporaryDirectory() as folder:
            lines = run_tool(PAGE % ("#3a6", BUTTONS), *OPTIONS, "--compare", folder)
        self.assertTrue(any("no baseline image" in line for line in of_check(lines, "visual-diff")))
        self.assertTrue(any("no baseline accessibility tree" in line for line in of_check(lines, "aria-snapshot")))


if __name__ == "__main__":
    unittest.main()
