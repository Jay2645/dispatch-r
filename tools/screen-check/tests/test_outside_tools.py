"""The outside tools: a run that wants one that is missing stops, and a run that does not want one never needs it.

python -m unittest discover tools/screen-check/tests
"""

import contextlib
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from playwright.sync_api import Error as PlaywrightError
from run_tool import CHECK
from screencheck import cli, jobs, long_language, session, sheet, sourcelint
from screencheck.report import Report

PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1></main></body></html>'


class MissingTools(unittest.TestCase):
    def test_a_missing_linter_stops_the_run(self):
        with mock.patch.object(sourcelint, "BIN", Path("/nonexistent")):
            self.assertTrue(cli.tools_missing(Report(["html-validate"], []), SimpleNamespace(sheet=None, compare=None)))

    def test_a_missing_pseudo_localization_library_stops_the_run(self):
        with mock.patch.object(long_language, "LIBRARY", Path("/nonexistent")):
            self.assertTrue(cli.tools_missing(Report(["long-language"], []), SimpleNamespace(sheet=None, compare=None)))

    def test_a_missing_contact_sheet_tool_stops_the_run(self):
        with mock.patch.object(cli, "BIN", Path("/nonexistent")):
            self.assertTrue(cli.tools_missing(Report(["clipped"], []), SimpleNamespace(sheet="sheet", compare=None)))

    def test_a_contact_sheet_that_cannot_be_made_is_a_tool_error_and_the_run_goes_on(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(sheet, "BIN", Path("/nonexistent")):
            run = SimpleNamespace(args=SimpleNamespace(sheet=folder, compare=None), report=Report([], []))
            sheet.write_sheet(run)
        self.assertTrue(any(check == "tool-error" for *_, check, _msg in run.report.rows))

    def test_checks_that_do_not_measure_speed_never_read_web_vitals(self):
        """web-vitals is installed only for layout-shift and slow; a component-style run must not touch it."""
        with tempfile.TemporaryDirectory() as folder:
            page = Path(folder) / "t.html"
            page.write_text(PAGE, encoding="utf-8")
            argv = ["check.py", str(page), "--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1"]
            with (
                mock.patch.object(session, "perf_script", side_effect=AssertionError("web-vitals was read")),
                mock.patch.object(sys, "argv", [*argv, "--checks", "component-style"]),
            ):
                self.assertIn(cli.main("t"), (0, 1))


class CouldNotRun(unittest.TestCase):
    """Exit status 2 means the tool could not run; 1 means it ran and found problems."""

    def test_a_contract_file_that_is_not_json_stops_the_run(self):
        with tempfile.TemporaryDirectory() as folder:
            page = Path(folder) / "t.html"
            page.write_text(PAGE, encoding="utf-8")
            (Path(folder) / "t.screens.json").write_text("{not json", encoding="utf-8")
            argv = ["check.py", str(page), "--widths", "412", "--themes", "light", "--looks", "a", "--checks", "axe"]
            with mock.patch.object(sys, "argv", argv):
                self.assertEqual(cli.main("t"), 2)

    def test_saved_output_that_is_not_problem_lines_stops_the_run(self):
        with tempfile.TemporaryDirectory() as folder:
            saved = Path(folder) / "out.txt"
            saved.write_text("not a problem line\n", encoding="utf-8")
            run = subprocess.run(  # noqa: S603 - this repository's own tool
                [sys.executable, str(CHECK), "--from-output", str(saved)], capture_output=True, text=True, check=False
            )
        self.assertEqual(run.returncode, 2, run.stderr[-300:])

    def test_a_failed_look_lookup_is_reported(self):
        with tempfile.TemporaryDirectory() as folder:
            page = Path(folder) / "t.html"
            page.write_text(PAGE, encoding="utf-8")
            argv = ["check.py", str(page), "--widths", "412", "--themes", "light", "--jobs", "1", "--checks", "clipped"]
            out = io.StringIO()
            with (
                mock.patch.object(jobs, "find_looks", side_effect=PlaywrightError("browser closed")),
                mock.patch.object(sys, "argv", argv),
                contextlib.redirect_stdout(out),
            ):
                cli.main("t")
        self.assertIn("tool-error", out.getvalue())

    def test_a_browser_that_cannot_start_in_a_worker_stops_the_run(self):
        with tempfile.TemporaryDirectory() as folder:
            page = Path(folder) / "t.html"
            page.write_text(PAGE, encoding="utf-8")
            run = subprocess.run(  # noqa: S603 - this repository's own tool
                [sys.executable, str(CHECK), str(page), "--widths", "412", "--jobs", "2", "--checks", "clipped"],
                capture_output=True,
                text=True,
                check=False,
                env={**os.environ, "PLAYWRIGHT_BROWSERS_PATH": folder},
            )
        self.assertEqual(run.returncode, 2, run.stderr[-500:])


if __name__ == "__main__":
    unittest.main()
