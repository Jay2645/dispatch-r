"""Tests of the workflow that runs the screen checker's tests on GitHub (https://github.com/).

A commit hook runs this file after a change to the workflow. The tests need no browser and no extra package.

    python tools/screen-check/tests/test_workflow.py
"""

import re
import unittest
from fnmatch import fnmatchcase
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKFLOW = (HERE.parents[2] / ".github" / "workflows" / "screen-check-tests.yml").read_text(encoding="utf-8")


class Workflow(unittest.TestCase):
    def test_github_runs_each_test_file_once(self):
        # Each job runs the test files whose names start with its letters. If a
        # name starts with a digit, such as test_3d.py, every job skips the file.
        groups = re.search(r"^ +letters: \[(.*)\]$", WORKFLOW, re.MULTILINE)[1].split(", ")
        self.assertIn('-p "test_[$LETTERS]*.py"', WORKFLOW)
        for file in HERE.glob("test_*.py"):
            with self.subTest(file.name):
                self.assertEqual(sum(fnmatchcase(file.name, f"test_[{group}]*.py") for group in groups), 1)

    def test_a_change_to_the_phone_testers_files_starts_the_workflow(self):
        # The workflow uses the same list of files for pushes to the main branch
        # and for pull requests.
        files = re.search(
            r"^  push:\n    branches: \[main\]\n    paths: &tested-files\n((?:      - .*\n)+)", WORKFLOW, re.MULTILINE
        )[1]
        self.assertIn("\n  pull_request:\n    paths: *tested-files\n", WORKFLOW)
        for file in (".claude/agents/phone-tester.md", ".agents/agents/phone-tester.md"):
            self.assertIn(f"      - {file}\n", files)


if __name__ == "__main__":
    unittest.main()
