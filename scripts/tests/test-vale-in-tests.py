#!/usr/bin/env python3
"""Checks that Vale (https://vale.sh/) reads the right strings in our tests.

When a test fails, it prints a message. Vale must check the wording of that
message, and must skip the strings that are only test data. The commit hooks
run this script with Vale on the path. Run it from the repository root:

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


class ValeInTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        shutil.copy(ROOT / ".vale.ini", self.folder)
        (self.folder / ".vale").symlink_to(ROOT / ".vale")
        (self.folder / "scripts/tests").mkdir(parents=True)

    def refused(self, name, line):
        (self.folder / name).write_text(line + "\n", encoding="utf-8")
        command = ["vale", "--output=line", name]
        result = subprocess.run(command, cwd=self.folder, capture_output=True, text=True, check=False)
        return "DispatchR.SerialComma" in result.stdout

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


if __name__ == "__main__":
    unittest.main()
