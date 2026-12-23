"""Checks that a page keeps the display settings of its theme until every check is done.

The README lists the settings of each theme. The contrast theme asks for more contrast. The
forced-colors check turns forced colors on. Every page starts with reduced motion.

python -m unittest discover tools/screen-check/tests
"""

import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from run_tool import BROWSER
from screencheck.colors import forced_page
from screencheck.report import Place, Report
from screencheck.session import Run, Target, js

TARGET = Target("page.html", "data:text/html,<p>Text</p>")


def matches(page, query):
    return page.evaluate(f"matchMedia('{query}').matches")


class MediaFeaturesHold(unittest.TestCase):
    def setUp(self):
        self.playwright = sync_playwright().start()
        self.addCleanup(self.playwright.stop)
        args = SimpleNamespace(look_keys=[], theme_keys=[], simulated=True)
        self.run_ = Run(self.playwright[BROWSER].launch(), args, Report(["forced-colors"], []))

    def opened(self, theme):
        ctx = self.run_.context("412", theme, "real")
        self.addCleanup(ctx.close)
        return ctx, self.run_.open(ctx, TARGET, Place("page.html", "412", theme, "real"))

    def test_a_progress_bar_that_keeps_moving_is_reported(self):
        _, page = self.opened("light")
        still = ('<progress value="0.5">', "<progress style='appearance: none'>", "<progress hidden>")
        page.set_content("".join(still))
        self.assertEqual(js(page, "motion()"), [])
        page.set_content("<progress>")
        self.assertEqual([check for check, _ in js(page, "motion()")], ["motion"])

    def test_more_contrast_holds_while_motion_is_allowed_and_after(self):
        _, page = self.opened("contrast")
        for motion in ("no-preference", "reduce"):
            page.emulate_media(reduced_motion=motion)
            self.assertTrue(matches(page, "(prefers-contrast: more)"), motion)

    def test_a_forced_colors_page_keeps_its_theme_and_reduced_motion(self):
        ctx, _ = self.opened("dark")
        page = forced_page(self.run_, ctx, TARGET, Place("page.html", "412", "dark", "real"))
        self.assertTrue(matches(page, "(forced-colors: active)"))
        self.assertTrue(matches(page, "(prefers-color-scheme: dark)"))
        self.assertTrue(matches(page, "(prefers-reduced-motion: reduce)"))
        page.emulate_media(reduced_motion="no-preference")
        self.assertTrue(matches(page, "(forced-colors: active)"))


if __name__ == "__main__":
    unittest.main()
