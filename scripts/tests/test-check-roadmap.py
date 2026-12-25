#!/usr/bin/env python3
"""Tests scripts/check-roadmap.py: python3 scripts/tests/test-check-roadmap.py"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-roadmap.py"
RECORD_LINE = "| Sign-in ([record 0011](architecture/0011-sign-in.md)) | done |\n"


class CheckRoadmap(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.write("docs/architecture/0011-sign-in.md", "# 0011. Sign-in\n\n**Status:** Accepted\n")
        requirements = "".join(f"- **INV-{number}.** The list shows each car.\n" for number in range(1, 5))
        self.write("docs/requirements/inventory.md", requirements)

    def write(self, name, text):
        file = self.root / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def findings(self, roadmap):
        self.write("docs/ROADMAP.md", roadmap)
        command = [sys.executable, str(SCRIPT)]
        result = subprocess.run(command, cwd=self.root, capture_output=True, text=True, check=False)
        found = result.stdout.splitlines()
        self.assertEqual(result.returncode, 1 if found else 0, result.stderr)
        return found

    def test_a_roadmap_that_names_everything_passes(self):
        self.assertEqual(self.findings(RECORD_LINE + "| Lists (INV-1 to INV-3, INV-4) | later |\n"), [])

    def test_a_requirement_that_no_line_names_is_reported(self):
        expected = "docs/ROADMAP.md: no line names INV-3. Add INV-3 to the piece that builds it."
        self.assertEqual(self.findings(RECORD_LINE + "| Lists (INV-1, INV-2, INV-4) | later |\n"), [expected])

    def test_a_longer_number_does_not_count_as_a_shorter_one(self):
        expected = "docs/ROADMAP.md: no line names INV-4. Add INV-4 to the piece that builds it."
        self.assertEqual(self.findings(RECORD_LINE + "| Lists (INV-1 to INV-3, INV-40) | later |\n"), [expected])

    def test_an_accepted_record_with_no_link_is_reported(self):
        expected = "docs/ROADMAP.md: no line links to architecture/0011-sign-in.md. Add a line for this record."
        self.assertEqual(self.findings("| Sign-in, record 0011 (INV-1 to INV-4) | done |\n"), [expected])

    def test_a_link_to_one_section_of_a_record_counts(self):
        roadmap = "| Roles ([record 0011](architecture/0011-sign-in.md#roles), INV-1 to INV-4) | done |\n"
        self.assertEqual(self.findings(roadmap), [])

    def test_a_record_that_is_not_accepted_needs_no_link(self):
        self.write("docs/architecture/0012-interface.md", "# 0012. Interface\n\n**Status:** Proposed\n")
        self.assertEqual(self.findings(RECORD_LINE + "| Lists (INV-1 to INV-4) | later |\n"), [])


if __name__ == "__main__":
    unittest.main()
