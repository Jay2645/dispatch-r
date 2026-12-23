#!/usr/bin/env python3
"""Tests scripts/check-outside-links.py with a stand-in for lychee (https://lychee.cli.rs/).

The stand-in prints a report in the format of lychee 0.24.2. The status texts were copied from reports
that lychee printed for a local web server and for our own documents.

    python3 scripts/tests/test-check-outside-links.py
"""

import datetime
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-outside-links.py"
URL = "https://station.example/"
NOT_FOUND = {"text": "Rejected status code: 404 Not Found", "code": 404}
GONE = {"text": "Rejected status code: 410 Gone", "code": 410}
NO_HEADING = {"text": "Cannot find fragment"}
NO_FILE = {"text": "File not found. Check if file exists and path is correct"}
TIMEOUT = {"text": "Timeout"}
BUSY = {"text": "Rejected status code: 503 Service Unavailable", "code": 503}
UNREACHABLE = {"text": "Network error: Connection refused - server may be down or port blocked"}
REPEATED = {"text": "Error (cached)"}


def days_ago(days):
    return (datetime.datetime.now(datetime.timezone.utc).date() - datetime.timedelta(days=days)).isoformat()


class OutsideLinks(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.record = self.folder / "record.json"

    def check(self, status=None, exit_status=2, options=()):
        """Runs the script on a made-up report. If you pass a status, the report has one failed link with that status."""
        links = [{"url": URL, "status": status, "span": {"line": 7}}] if status else []
        timed_out = status == TIMEOUT
        report = {"error_map": {}, "timeout_map": {}}
        report["timeout_map" if timed_out else "error_map"] = {"README.md": links}
        lychee = self.folder / "lychee"
        lychee.write_text(f"#!/bin/sh\ncat <<'END'\n{json.dumps(report)}\nEND\nexit {exit_status if status else 0}\n")
        lychee.chmod(0o755)
        command = [sys.executable, str(SCRIPT), str(lychee), str(self.record), *options]
        return subprocess.run(command, capture_output=True, text=True, check=False)

    def failing_since(self, days):
        self.record.write_text(json.dumps({URL: days_ago(days)}))

    def recorded(self):
        return json.loads(self.record.read_text())

    def test_a_link_that_is_certainly_broken_is_reported_at_once(self):
        for status in (NOT_FOUND, GONE, NO_HEADING, NO_FILE):
            with self.subTest(status["text"]):
                run = self.check(status)
                self.assertEqual(run.returncode, 1)
                self.assertIn(f"README.md:7: {URL}: {status['text']}", run.stderr)

    def test_a_site_that_does_not_answer_is_recorded_and_not_reported(self):
        for status in (TIMEOUT, BUSY, UNREACHABLE, REPEATED):
            with self.subTest(status["text"]):
                self.record.unlink(missing_ok=True)
                run = self.check(status)
                self.assertEqual((run.returncode, run.stderr), (0, ""))
                self.assertEqual(self.recorded(), {URL: days_ago(0)})

    def test_a_site_with_no_answer_for_thirteen_days_keeps_its_first_date(self):
        self.failing_since(13)
        self.assertEqual(self.check(TIMEOUT).returncode, 0)
        self.assertEqual(self.recorded(), {URL: days_ago(13)})

    def test_a_site_with_no_answer_for_fourteen_days_is_reported(self):
        self.failing_since(14)
        run = self.check(TIMEOUT)
        self.assertEqual(run.returncode, 1)
        self.assertIn(f"README.md:7: {URL}: no answer for 14 days", run.stderr)
        self.assertEqual(self.recorded(), {URL: days_ago(14)})

    def test_an_answer_clears_the_record(self):
        self.failing_since(13)
        self.assertEqual(self.check().returncode, 0)
        self.assertEqual(self.recorded(), {})

    def test_a_dry_run_reports_and_leaves_the_record_alone(self):
        self.failing_since(14)
        before = self.record.read_text()
        self.assertEqual(self.check(NOT_FOUND, options=["--dry-run"]).returncode, 1)
        self.assertEqual(self.record.read_text(), before)

    def test_a_failure_of_lychee_itself_is_an_error(self):
        run = self.check(TIMEOUT, exit_status=3)
        self.assertEqual(run.returncode, 1)
        self.assertIn("lychee failed with status 3", run.stderr)
        self.assertFalse(self.record.exists())


if __name__ == "__main__":
    unittest.main()
