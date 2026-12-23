#!/usr/bin/env python3
"""Tests scripts/check-copied-text.py: python3 scripts/tests/test-check-copied-text.py"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-copied-text.py"
TEN = "every caboose on the hill needs a brake check today"
JAVA = "java/src/jmri/Caboose.java"
ENV = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}


def write(folder, files):
    for name, text in files.items():
        path = Path(folder) / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


class CopiedText(unittest.TestCase):
    def check(self, ours, theirs):
        with tempfile.TemporaryDirectory() as repo, tempfile.TemporaryDirectory() as clone:
            write(repo, ours)
            write(clone, theirs)
            subprocess.run(["git", "init", "-q"], cwd=repo, env=ENV, check=True)
            subprocess.run(["git", "add", "."], cwd=repo, env=ENV, check=True)
            command = [sys.executable, str(SCRIPT), clone]
            result = subprocess.run(command, cwd=repo, env=ENV, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout + result.stderr

    def assert_reported(self, ours, theirs, passage=TEN):
        status, output = self.check(ours, theirs)
        self.assertEqual(status, 1, "the copied words were not reported")
        self.assertIn(f'"{passage}"', output)
        for name in (*ours, *theirs):
            self.assertIn(name, output)

    def assert_passes(self, ours, theirs):
        self.assertEqual(self.check(ours, theirs), (0, ""))

    def test_ten_words_in_a_row_are_reported(self):
        self.assert_reported({"a.md": TEN}, {JAVA: TEN})

    def test_nine_words_in_a_row_pass(self):
        self.assert_passes({"a.md": TEN}, {JAVA: TEN.replace("today", "tomorrow")})

    def test_a_longer_passage_is_reported_once_and_in_full(self):
        passage = f"{TEN} before the train leaves"
        status, output = self.check({"a.md": f"Look: {passage}."}, {JAVA: passage})
        self.assertEqual(status, 1)
        self.assertEqual(output.count("\n"), 1, output)
        self.assertIn(f'"{passage}"', output)

    def test_wrapping_case_and_punctuation_do_not_hide_a_copy(self):
        ours = "/// Every caboose, on the hill,\n/// needs a brake check today.\n"
        self.assert_reported({"src/lib.rs": ours}, {JAVA: f"/* {TEN} */"})

    def test_help_pages_are_read_without_their_tags(self):
        page = TEN.replace("hill", '<a href="hill.html">hill</a>')
        self.assert_reported({"a.md": TEN}, {"help/en/html/caboose.shtml": page})

    def test_english_screen_text_is_read(self):
        self.assert_reported({"a.md": TEN}, {"java/src/jmri/CabooseBundle.properties": f"Tip = {TEN}"})

    def test_formatting_in_screen_text_does_not_hide_a_copy(self):
        tip = "Tip = " + TEN.replace("the hill", "<b>the hill</b>").replace("brake check", "brake\\ncheck")
        self.assert_reported({"a.md": TEN}, {"java/src/jmri/CabooseBundle.properties": tip})

    def test_a_comparison_in_code_is_not_a_tag(self):
        self.assert_reported({"a.md": TEN}, {JAVA: f"if (a < b) {{ /* {TEN} */ }} else if (c > d) {{}}"})

    def test_sample_scripts_are_read(self):
        self.assert_reported({"a.md": TEN}, {"jython/Caboose.py": f"# {TEN}"})

    def test_a_script_in_a_test_layout_is_read(self):
        self.assert_reported({"tests/sample.jmri/make_railroad.py": f"# {TEN}"}, {JAVA: TEN})

    def test_the_same_python_imports_pass(self):
        imports = "from jmri.jmrit.roster import Roster\nfrom jmri.jmrit.roster import RosterEntry\n"
        self.assert_passes({"a.py": imports}, {"jython/Caboose.py": f"{imports}#{imports}"})

    def test_a_web_address_is_not_a_passage(self):
        address = "https://example.com/" + TEN.replace(" ", "/")
        self.assert_passes({"a.md": address}, {JAVA: address})

    def test_counting_passes(self):
        # One of our track plans and a JMRI (https://www.jmri.org/) class both list the numbers from 10 to 21.
        ours = '"pieces": [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]'
        self.assert_passes({"plan.omrif": ours}, {JAVA: "{ 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21 }"})

    def test_a_copied_table_of_numbers_is_reported(self):
        table = "3 14 15 92 65 35 89 79 32 38"
        self.assert_reported({"a.rs": table}, {JAVA: table}, table)

    def test_counting_does_not_hide_the_copied_words_beside_it(self):
        ours = f"1 2 3 4 5 6 7 8 9 10 11 {TEN}"
        self.assertEqual(self.check({"a.md": ours}, {JAVA: ours})[0], 1)

    def test_a_submodule_is_skipped(self):
        commit = ["git", "-c", "user.name=a", "-c", "user.email=a@example.com", "commit", "-q", "--allow-empty"]
        with tempfile.TemporaryDirectory() as repo, tempfile.TemporaryDirectory() as clone:
            railroad = Path(repo, "railroad")
            write(clone, {JAVA: TEN})
            subprocess.run(["git", "init", "-q", str(railroad)], env=ENV, check=True)
            subprocess.run([*commit, "-m", "Empty"], cwd=railroad, env=ENV, check=True)
            subprocess.run(["git", "init", "-q"], cwd=repo, env=ENV, check=True)
            subprocess.run(["git", "add", "railroad"], cwd=repo, env=ENV, check=True, capture_output=True)
            write(railroad, {"notes.md": TEN})
            command = [sys.executable, str(SCRIPT), clone]
            result = subprocess.run(command, cwd=repo, env=ENV, capture_output=True, text=True, check=False)
        self.assertEqual((result.returncode, result.stdout + result.stderr), (0, ""))

    def test_a_folder_without_jmri_is_an_error(self):
        status, output = self.check({"a.md": TEN}, {"README.md": TEN})
        self.assertEqual(status, 1)
        self.assertIn("none of JMRI's text", output)


if __name__ == "__main__":
    unittest.main()
