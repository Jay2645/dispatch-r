"""The one way the browser tests run check.py on a page.

A run that crashed prints nothing on standard output, and a test that expects "no problems" would pass on
it. For a test to pass, the run must exit 0 (clean) or 1 (problems found) and print nothing on standard
error. Otherwise the test fails with the message the tool printed.
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from screencheck.checklist import CANNOT_RUN
from screencheck.report import parse_line

CHECK = Path(__file__).resolve().parent.parent / "check.py"
CHECK_FIELD = 5  # the sixth tab-separated field of a problem line
# The browser that the tests use.
BROWSER = os.environ.get("SCREEN_CHECK_BROWSER", "chromium")
# The tests pass these options to check.py to keep each run quick.
QUICK_RUN = ("--browser", BROWSER, "--themes", "light", "--jobs", "1")
OK_EXIT_CODES = (0, 1)


def needs(check):
    """Skips a test when the browser cannot run the check that the test needs."""
    return unittest.skipIf(check in CANNOT_RUN[BROWSER], f"{BROWSER} cannot run {check}")


def run_pages(pages, *options, files=()):
    """Runs check.py on several pages and returns the lines that it printed.

    `pages` lists the name and text of each page. `files` lists the name and text of each file that the pages load,
    such as a stylesheet.
    """
    with tempfile.TemporaryDirectory() as folder:
        for name, text in files:
            (Path(folder) / name).write_text(text, encoding="utf-8")
        paths = []
        for name, html in pages:
            (Path(folder) / name).write_text(html, encoding="utf-8")
            paths.append(str(Path(folder) / name))
        run = subprocess.run(  # noqa: S603 - runs this repository's own tool
            [sys.executable, str(CHECK), *paths, "--browser", BROWSER, *options],
            capture_output=True,
            text=True,
            check=False,
        )
    if run.returncode not in OK_EXIT_CODES or run.stderr.strip():
        raise AssertionError(f"check.py exited {run.returncode}; standard error:\n{run.stderr}")
    lines = run.stdout.splitlines()
    failed = [line for line in lines if check_of(line) == "tool-error"]
    if failed and "tool-error" not in " ".join(options):  # a check that crashed must not pass as clean
        raise AssertionError("the tool could not finish its work:\n" + "\n".join(failed))
    return lines


def check_of(line):
    """The check name in a problem line, or None for a line that is not one (the final count)."""
    try:
        return parse_line(line)[CHECK_FIELD]
    except ValueError:
        return None


def of_check(lines, check):
    """The problem lines whose check field is `check`."""
    return [line for line in lines if check_of(line) == check]


def run_tool(html, *options):
    """Runs check.py on one page, given as its text, and returns the lines it printed."""
    return run_pages([("t.html", html)], *options)


class RunToolWorks(unittest.TestCase):
    PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1></main></body></html>'

    def test_a_run_that_fails_fails_the_test_instead_of_looking_clean(self):
        with self.assertRaises(AssertionError):
            run_tool(self.PAGE, "--checks", "no-such-check")

    def test_a_clean_run_returns_its_lines(self):
        lines = run_tool(self.PAGE, "--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1")
        self.assertTrue(lines and lines[-1].endswith("problems"))


if __name__ == "__main__":
    unittest.main()
