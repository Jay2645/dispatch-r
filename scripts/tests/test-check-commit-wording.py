#!/usr/bin/env python3
"""Tests scripts/check-commit-wording.sh on made-up commit messages.

The commit hooks run these tests for you. To run them yourself, install Vale
(https://vale.sh/) and use this command from the repository root:

    python3 scripts/tests/test-check-commit-wording.py
"""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

BAD = "The roster lists cars, engines and track."
GOOD = "The roster lists cars, engines, and track."
SCISSORS = "# ------------------------ >8 ------------------------"
# Claude Code (https://claude.com/product/claude-code) sets this variable for
# every command that it runs.
NOT_CLAUDE_CODE = {name: value for name, value in os.environ.items() if name != "CLAUDE_CODE_CHILD_SESSION"}
GIT_SETTING = {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "dispatchr.agent"}
AGENT = {**NOT_CLAUDE_CODE, **GIT_SETTING, "GIT_CONFIG_VALUE_0": "true"}
PERSON = {**NOT_CLAUDE_CODE, **GIT_SETTING, "GIT_CONFIG_VALUE_0": "false"}
HABIT = "Add the roster\n\nOf course the roster is sorted.\n"


class CommitWording(unittest.TestCase):
    def run_script(self, *arguments, environment=AGENT):
        command = ["sh", "scripts/check-commit-wording.sh", *arguments]
        return subprocess.run(command, env=environment, capture_output=True, text=True, check=False)

    def check(self, message, environment=AGENT):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "message.txt"
            path.write_text(message, encoding="utf-8")
            return self.run_script(str(path), environment=environment)

    def assert_passes(self, message):
        result = self.check(message)
        self.assertEqual((result.returncode, result.stdout + result.stderr), (0, ""))

    def test_a_refused_sentence_in_the_body(self):
        result = self.check(f"Add the roster\n\n{BAD}\n")
        self.assertEqual(result.returncode, 1)
        self.assertIn("DispatchR.SerialComma", result.stdout)

    def test_a_writing_habit_of_llms_in_an_agents_message(self):
        result = self.check(HABIT)
        self.assertEqual(result.returncode, 1)
        self.assertIn("ai-tells.SycophancyMarkers", result.stdout)

    def test_a_person_is_not_told_about_writing_habits_of_llms(self):
        result = self.check(HABIT, environment=PERSON)
        self.assertEqual((result.returncode, result.stdout + result.stderr), (0, ""))

    def test_a_refused_summary(self):
        self.assertEqual(self.check(f"Add cars, engines and track\n\n{GOOD}\n").returncode, 1)

    def test_a_project_named_in_the_summary_and_the_body(self):
        summary = "Read the files of JMRI"
        self.assert_passes(f"{summary}\n\nJMRI (https://www.jmri.org/) saves cars.\n")
        self.assertIn("DispatchR.UnlinkedProject", self.check(f"{summary}\n\nJMRI saves cars.\n").stdout)

    def test_a_message_that_cannot_be_read(self):
        self.assertEqual(self.run_script("no-such-file").returncode, 2)
        self.assertEqual(self.run_script("scripts").returncode, 2)
        self.assertEqual(self.run_script().returncode, 2)

    def test_a_good_message(self):
        self.assert_passes(f"Add the roster\n\n{GOOD}\n\nCo-Authored-By: Sam <sam@example.com>\n")

    def test_the_comments_and_the_diff_that_git_adds(self):
        self.assert_passes(f"Add the roster\n\n{GOOD}\n# {BAD}\n{SCISSORS}\n+{BAD}\n")

    def test_the_messages_that_git_writes(self):
        for message in (
            "Merge branch 'main' into roster\n",
            "Merge branches 'cars', 'engines' and 'track'\n",
            "Merge remote-tracking branch 'origin/main' into roster\n",
            "fixup! Add the roster\n",
            f'Revert "Merge branch"\n\nThis reverts commit {"0123456789" * 4}, reversing\nchanges made to {"89abcdef01" * 4}.\n',
            f"amend! Add the roster\n\nAdd the roster\n\n{GOOD}\n",
            'Revert "Add cars, engines and track"\n\nThis reverts commit 0123456789abcdef.\n',
            'Reapply "Add cars, engines and track"\n\nThis reverts commit 0123456789abcdef.\n',
        ):
            with self.subTest(message):
                self.assert_passes(message)


if __name__ == "__main__":
    unittest.main()
