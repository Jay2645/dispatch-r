"""The `--browser` option of `check.py` chooses which browser opens the page that you check.

These tests make sure that `check.py` uses that browser and skips the checks that the browser cannot run.

python -m unittest discover tools/screen-check/tests
"""

import subprocess
import sys
import unittest

from run_tool import BROWSER, CHECK, run_tool
from screencheck.checklist import CANNOT_RUN

# The test page prints the browser's user agent. This table lists the word that the test looks for in the
# user agent of each browser.
NAMES = {"chromium": "Chrome/", "firefox": "Firefox/", "webkit": "Version/"}
PAGE = '<!doctype html><html lang="en"><head><title>t</title></head><body>Text<script>console.error(navigator.userAgent.split(" ").slice(-2).join(" "))</script></body></html>'


def check_py(*options):
    """Runs check.py with the options that a test gives."""
    return subprocess.run(  # noqa: S603 - this repository's own tool
        [sys.executable, str(CHECK), *options], capture_output=True, text=True, check=False
    )


class Browsers(unittest.TestCase):
    def test_the_page_opens_in_the_browser_asked_for(self):
        lines = run_tool(PAGE, "--widths", "412", "--themes", "light", "--looks", "a", "--checks", "console")
        self.assertIn(NAMES[BROWSER], lines[0])

    def test_a_check_that_the_browser_cannot_run_is_refused(self):
        run = check_py("page.html", "--browser", "firefox", "--checks", "slow")
        self.assertEqual(run.returncode, 2)
        self.assertIn("firefox cannot run the check 'slow'", run.stderr)

    def test_the_list_of_checks_holds_only_those_the_browser_can_run(self):
        for browser, left_out in CANNOT_RUN.items():
            names = {line.split()[0] for line in check_py("--list-checks", "--browser", browser).stdout.splitlines()}
            self.assertIn("clipped", names)
            self.assertEqual(names & left_out, set(), browser)


if __name__ == "__main__":
    unittest.main()
