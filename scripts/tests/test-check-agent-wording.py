#!/usr/bin/env python3
"""Tests scripts/check-agent-wording.py in a throwaway repository.

The commit hooks run these tests for you. To run them yourself, install Vale
(https://vale.sh/) and use this command from the repository root:

    python3 scripts/tests/test-check-agent-wording.py
"""

import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# HABIT starts with a phrase that the rule ai-tells.SycophancyMarkers refuses.
HABIT = "Of course the roster is sorted."
PLAIN = "The roster is sorted."
# The options that let git commit where no name or address is set.
AUTHOR = ("-c", "user.name=t", "-c", "user.email=t@example.com")
ON = re.compile(r"^((?:ai-tells|AvoidAIWriting)\.\w+) *= *(\w+)", re.MULTILINE)
# People have to pass these rules of ours too.
FOR_EVERYONE = {
    "AgentOnly", "HeadingCapitals", "HistoryNote", "OldBehavior",
    "SerialComma", "StaleClaim", "UnfinishedWork", "UnlinkedProject",
}  # fmt: skip


class AgentWording(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        shutil.copy(ROOT / ".vale.ini", self.folder)
        (self.folder / ".vale").symlink_to(ROOT / ".vale")
        self.environment = {
            name: value for name, value in os.environ.items() if not name.startswith(("GIT_", "PRE_COMMIT"))
        }
        self.run_in_folder("git", "init", "-q")

    def run_in_folder(self, *command, text=None, **variables):
        return subprocess.run(
            command, cwd=self.folder, env={**self.environment, **variables}, input=text,
            capture_output=True, text=True, check=False,
        )  # fmt: skip

    def write(self, *lines):
        (self.folder / "notes.md").write_text("# Notes\n\n" + "\n\n".join(lines) + "\n", encoding="utf-8")

    def commit(self, *lines, by_agent=True):
        self.write(*lines)
        self.run_in_folder("git", "add", "notes.md")
        message = "Add notes\n\nAssisted-by: LLM\n" if by_agent else "Add notes\n"
        self.run_in_folder("git", *AUTHOR, "commit", "-qm", message)

    def check(self, *arguments, **options):
        script = str(ROOT / "scripts/check-agent-wording.py")
        result = self.run_in_folder("python3", script, *arguments, **options)
        self.assertIn(result.returncode, (0, 1), result.stderr)
        return result.returncode, result.stdout

    def assert_refused(self, line, *arguments, **options):
        status, report = self.check(*arguments, **options)
        self.assertEqual(status, 1, report)
        self.assertIn(f":{line}:ai-tells.SycophancyMarkers:", report)

    def test_vale_by_itself_shows_a_person_nothing(self):
        self.write(HABIT)
        result = self.run_in_folder("vale", "--output=line", "notes.md")
        self.assertEqual((result.returncode, result.stdout), (0, ""))

    def test_a_new_file(self):
        self.write(HABIT)
        self.assert_refused(3, "notes.md")

    def test_a_new_file_that_is_staged(self):
        self.run_in_folder("git", *AUTHOR, "commit", "-qm", "Start", "--allow-empty")
        self.write(HABIT)
        self.run_in_folder("git", "add", "notes.md")
        self.assert_refused(3, "notes.md")

    def test_a_line_that_the_change_adds(self):
        self.commit(PLAIN)
        self.write(PLAIN, HABIT)
        self.assert_refused(5, "notes.md")

    def test_a_line_that_the_change_leaves_alone(self):
        self.commit(HABIT)
        self.write(HABIT, PLAIN)
        self.assertEqual(self.check("notes.md"), (0, ""))

    def test_the_lines_between_two_commits(self):
        self.commit(HABIT)
        self.commit(HABIT, PLAIN)
        self.commit(HABIT, PLAIN, HABIT)
        between = {"PRE_COMMIT_FROM_REF": "HEAD~2", "PRE_COMMIT_TO_REF": "HEAD"}
        status, report = self.check("notes.md", **between)
        self.assertEqual(status, 1, report)
        self.assertNotIn(":3:", report)
        self.assertIn(":7:", report)

    def test_a_line_that_a_person_committed_in_the_same_range(self):
        self.commit(PLAIN)
        self.commit(PLAIN, HABIT, by_agent=False)
        self.commit(PLAIN, HABIT, PLAIN)
        between = {"PRE_COMMIT_FROM_REF": "HEAD~2", "PRE_COMMIT_TO_REF": "HEAD"}
        self.assertEqual(self.check("notes.md", **between), (0, ""))

    def test_a_file_that_the_change_moves(self):
        self.commit(HABIT, PLAIN, PLAIN, by_agent=False)
        self.run_in_folder("git", "mv", "notes.md", "moved.md")
        with (self.folder / "moved.md").open("a", encoding="utf-8") as moved:
            moved.write(f"\n{PLAIN}\n")

        self.run_in_folder("git", "add", "moved.md")
        self.assertEqual(self.check("moved.md"), (0, ""))

    def test_text_from_standard_input(self):
        self.assert_refused(1, "--path", "commit-message.md", text=f"{HABIT}\n")
        self.assertEqual(self.check("--path", "commit-message.md", text=f"{PLAIN}\n"), (0, ""))

    def test_file_names_and_a_path_together_are_refused(self):
        script = str(ROOT / "scripts/check-agent-wording.py")
        result = self.run_in_folder("python3", script, "--path", "message.md", "notes.md", text=PLAIN)
        self.assertEqual(result.returncode, 2)

    def test_the_mark_at_the_end_of_a_description_passes(self):
        self.write(PLAIN, "Assisted-by: LLM")
        self.assertEqual(self.run_in_folder("vale", "--output=line", "notes.md").stdout, "")
        self.assertEqual(self.check("notes.md"), (0, ""))
        self.write(HABIT, "Assisted-by: LLM")
        self.assert_refused(3, "notes.md")

    def test_the_script_may_name_the_line_that_it_asks_git_for(self):
        (self.folder / "scripts").mkdir()
        script = self.folder / "scripts/check-agent-wording.py"
        script.write_text('trailer = "%(trailers:key=Assisted-by,valueonly)"\n', encoding="utf-8")
        result = self.run_in_folder("vale", "--output=line", "scripts/check-agent-wording.py")
        self.assertNotIn("Assisted", result.stdout)

    def test_each_of_our_rules_is_for_everyone_or_for_agents(self):
        settings = (ROOT / ".vale.ini").read_text(encoding="utf-8")
        for rule in (ROOT / ".vale/DispatchR").glob("*.yml"):
            if rule.name == "DispatchR.test.yml":
                continue

            with self.subTest(rule.stem):
                for_agents = f"DispatchR.{rule.stem} = warning\n" in settings
                advice = (
                    f"If only agents have to pass the rule, add 'DispatchR.{rule.stem} = warning' to .vale.ini. "
                    "If people have to pass it too, add the rule to FOR_EVERYONE in this test."
                )
                self.assertNotEqual(rule.stem in FOR_EVERYONE, for_agents, advice)

    def test_a_shape_rule_of_ours_is_for_agents(self):
        self.write("The script prints a warning if anything is.")
        self.assertEqual(self.run_in_folder("vale", "--output=line", "notes.md").stdout, "")
        status, report = self.check("notes.md")
        self.assertEqual(status, 1, report)
        self.assertIn("DispatchR.CutShort", report)

    def test_each_rule_set_to_warning_has_a_file(self):
        settings = (ROOT / ".vale.ini").read_text(encoding="utf-8")
        names = re.findall(r"^([\w-]+)\.(\w+) *= *warning", settings, re.MULTILINE)
        for style, rule in names:
            with self.subTest(f"{style}.{rule}"):
                self.assertTrue((ROOT / ".vale" / style / f"{rule}.yml").is_file(), "The name is misspelled.")

    def test_no_rule_of_the_two_packages_is_an_error(self):
        settings = (ROOT / ".vale.ini").read_text(encoding="utf-8")
        levels = dict(ON.findall(settings))
        self.assertNotIn("error", levels.values())
        # BasedOnStyles turns on every rule in a package. Each rule keeps the
        # level that the package gives it.
        for rule in (ROOT / ".vale/AvoidAIWriting").glob("*.yml"):
            if re.search(r"^level: error", rule.read_text(encoding="utf-8"), re.MULTILINE):
                with self.subTest(rule.stem):
                    self.assertIn(f"AvoidAIWriting.{rule.stem}", levels)


if __name__ == "__main__":
    unittest.main()
