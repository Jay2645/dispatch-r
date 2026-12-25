#!/usr/bin/env python3
"""Checks how Vale (https://vale.sh/) reads the strings in our code.

When a test fails, it prints a message. Vale must check the wording of that
message, and must skip the strings that are only test data. In every file, Vale
must read a string and the comment below the string as two separate texts. The
commit hooks run this script with Vale on the path. Run it from the repository
root:

    python3 scripts/tests/test-vale-in-tests.py
"""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path.cwd()
BAD = "trains, cars and track"

PYTHON_MESSAGES = [
    f'"""{BAD.capitalize()}."""',
    f'self.fail("{BAD}")',
    f'self.fail(f"{BAD} {{count}}")',
    f'raise AssertionError("{BAD} " "are missing")',
    f'raise ValueError("lost " + name + ": {BAD}")',
    f'self.skipTest("{BAD}")',
    f'@unittest.skipUnless(ready, "{BAD}")\ndef test_notes(): pass',
    f'self.assertTrue(found, "{BAD}")',
    f'self.assertEqual(found, wanted, "{BAD}: " + name)',
    f'self.assertAlmostEqual(found, wanted, places=2, msg="{BAD}")',
]
PYTHON_DATA = [
    f'write(notes, "{BAD}")',
    f'self.assertEqual(found, "{BAD}")',
    f'self.assertEqual("{BAD} " + name, found)',
]
SHELL_MESSAGES = [
    f'fail "{BAD}"',
    f'expect 0 "{BAD}"',
    f'echo "FAIL: {BAD}"',
    f'echo "test-notes: {BAD}"',
]
SHELL_DATA = [f'echo "{BAD}" >notes.md', f"echo '{BAD}' >notes.md"]
RUST_MESSAGES = [
    f'found.expect("{BAD}");',
    f'found.expect_err("{BAD}");',
    f'found.ok_or("{BAD}")?;',
    f'Err("{BAD}".into())',
    f'Err(format!("{BAD} {{count}}").into())',
    f'panic!("{BAD}");',
    f'assert!(found, "{BAD}");',
    f'assert_eq!(found, wanted, "{BAD}");',
    f'assert_eq!(\n    count(found, 2),\n    "wanted",\n    "{BAD} {{name}}",\n    name\n);',
    f'assert_ne!(found, wanted, "{BAD}");',
]
RUST_DATA = [
    f'let folder = root.join("{BAD}");',
    f'assert!(found == "{BAD}");',
    f'assert!(names.contains(&"{BAD}"));',
    f'assert_eq!(found, "{BAD}");',
    f'assert_eq!(count(found, 2), "{BAD}");',
]

# The rule LabelWithClaim refuses this string and comment if Vale reads both as
# one sentence.
STRING = '"The label"'
COMMENT = "On this page, the file that a person edits is open."
COMMENT_BELOW_STRING = {
    "notes.js": f"show(\n  {STRING},\n  // {COMMENT}\n);",
    "notes.py": f"show(\n    {STRING},\n    # {COMMENT}\n)",
    "notes.rs": f"fn a() {{\n    show(\n        {STRING},\n        // {COMMENT}\n    );\n}}",
    "crates/notes/tests/notes.rs": f"fn a() {{\n    found.expect(\n        {STRING}\n        // {COMMENT}\n    );\n}}",
    "scripts/tests/test-notes.py": f"fail(\n    {STRING}\n    # {COMMENT}\n)",
}


class ValeInTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        shutil.copy(ROOT / ".vale.ini", self.folder)
        (self.folder / ".vale").symlink_to(ROOT / ".vale")
        (self.folder / "scripts/tests").mkdir(parents=True)
        (self.folder / "crates/notes/tests/common").mkdir(parents=True)
        (self.folder / "tools/notes").mkdir(parents=True)
        (self.folder / "crates/notes/src").mkdir()

    def reports(self, name, line, *options):
        (self.folder / name).write_text(line + "\n", encoding="utf-8")
        command = ["vale", "--output=line", *options, name]
        result = subprocess.run(command, cwd=self.folder, capture_output=True, text=True, check=False)
        self.assertIn(result.returncode, (0, 1), result.stderr)
        return result.stdout

    def refused(self, name, line):
        return "DispatchR.SerialComma" in self.reports(name, line)

    def check(self, name, messages, data):
        for line in messages:
            with self.subTest(line):
                self.assertTrue(self.refused(name, line), "Vale skipped this message")

        for line in data:
            with self.subTest(line):
                self.assertFalse(self.refused(name, line), "Vale read this test data")

    def test_python(self):
        self.check("scripts/tests/test-notes.py", PYTHON_MESSAGES, PYTHON_DATA)

    def test_shell(self):
        self.check("scripts/tests/test-notes.sh", SHELL_MESSAGES, SHELL_DATA)

    def test_rust(self):
        messages = [f"fn notes() {{ {line} }}" for line in RUST_MESSAGES]
        data = [f"fn notes() {{ {line} }}" for line in RUST_DATA]
        self.check("crates/notes/tests/notes.rs", messages, data)

    def test_file_path_in_a_rust_test(self):
        line = 'fn notes() { root.join("club/link /cars."); }'
        self.assertEqual(self.reports("crates/notes/tests/common/mod.rs", line), "")

    def test_the_name_of_an_assertion(self):
        line = 'fn notes() { assert_ne!(found, wanted, "The cars match."); }'
        self.assertEqual(self.reports("crates/notes/tests/notes.rs", line), "")

    def test_the_name_of_a_command_in_a_shell_test(self):
        for line in (
            '# The hook gives the answer that we expect\nexpect 0 "The cars match."',
            '# The line comes from echo\necho "FAIL: the cars match."',
        ):
            with self.subTest(line):
                reports = self.reports("scripts/tests/test-notes.sh", line)
                self.assertNotIn("LexicalIllusions", reports)

    def test_comment_in_a_container_file(self):
        for name in ("Dockerfile", "tools/notes/Dockerfile", ".dockerignore"):
            with self.subTest(name):
                self.assertTrue(self.refused(name, f"# {BAD.capitalize()}."), "Vale skipped this comment")

    def test_code_in_a_container_comment(self):
        for name in ("Dockerfile", ".dockerignore"):
            with self.subTest(name):
                self.assertFalse(self.refused(name, f"# The `{BAD}` example."), "Vale read the words in backticks")

    def test_reading_level_of_a_dockerfile(self):
        line = "# Organizational considerations necessitate comprehensive interoperability documentation."
        self.assertIn("Readability.FleschKincaid", self.reports("Dockerfile", line))

    def test_setting_for_the_builder_in_a_dockerfile(self):
        self.assertEqual(self.reports("Dockerfile", "# syntax=docker/dockerfile:1\n\nFROM scratch"), "")

    def test_comment_below_a_string(self):
        for name, lines in COMMENT_BELOW_STRING.items():
            with self.subTest(name):
                self.assertEqual(self.reports(name, lines), "")
                # LabelWithClaim is a warning, and Vale hides warnings by default.
                options = ("--minAlertLevel=warning", '--filter=.Name == "DispatchR.LabelWithClaim"')
                self.assertEqual(self.reports(name, lines, *options), "", "Vale joined the comment to the string")

    def test_a_key_in_rust_code(self):
        for code, is_read in (
            ('message("yard-previous");', False),
            ('rsx! { button { "data-control": "previous-page" } }', False),
            ('message("previous");', True),
            ('message("Open the previous page.");', True),
            ('message("Open the well-known previous page.");', True),
        ):
            with self.subTest(code):
                printed = self.reports("crates/notes/src/lib.rs", f"fn notes() {{ {code} }}")
                self.assertEqual("PlainLanguage.SimpleWords" in printed, is_read)

    def test_an_address_in_python_code(self):
        for line, is_read in (
            ('read("actions/runs?event=push")', False),
            ("# Reads `actions/runs?event=push`.", False),
            ("# Runs `gh api repos/cars/actions/runs?event=push`.", False),
            ('read("Look at cars/trains here.")', True),
        ):
            with self.subTest(line):
                printed = self.reports("scripts/notes.py", line)
                self.assertEqual("Google.Slashes" in printed, is_read)


if __name__ == "__main__":
    unittest.main()
