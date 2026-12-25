"""Tests that run the round-trip tool with a real copy of JMRI (https://www.jmri.org/).

If JMRI_FOLDER names the folder of an unpacked release, the tests run. Use
JMRI 5.16 or newer. JMRI saved the sample railroads. JMRI should change nothing
when it saves sample.jmri again. sample_train.jmri has no train file and no route
file. JMRI changes sample_train.jmri when it saves it.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(TOOL))

from roundtrip import round_trip

LAYOUTS = TOOL.parent.parent / "crates" / "jmri-records" / "tests" / "layouts"
JMRI = os.environ.get("JMRI_FOLDER")


@unittest.skipUnless(JMRI, "JMRI_FOLDER is not set")
class InJmri(unittest.TestCase):
    def changes(self, layout: str) -> list[str]:
        with tempfile.TemporaryDirectory() as work:
            _, found = round_trip(shutil.which("java"), Path(JMRI).resolve(), LAYOUTS / layout, Path(work))
            return found

    def test_the_exit_status_tells_no_changes_from_changes(self):
        tool = [sys.executable, str(TOOL / "roundtrip.py"), "--jmri", JMRI]
        same = subprocess.run([*tool, str(LAYOUTS / "sample.jmri")], capture_output=True, check=False)
        changed = subprocess.run([*tool, str(LAYOUTS / "sample_train.jmri")], capture_output=True, check=False)
        self.assertEqual((same.returncode, changed.returncode), (0, 1))

    def test_jmri_keeps_a_railroad_with_a_roster_as_it_is(self):
        self.assertEqual(self.changes("sample.jmri"), [])

    def test_a_layout_with_no_roster_gets_none(self):
        found = self.changes("sample_train.jmri")
        self.assertEqual([line for line in found if line.startswith("roster")], [])

    def test_a_roster_entry_with_no_file_gets_none(self):
        found = self.changes("mega.jmri")
        self.assertEqual([line for line in found if line.startswith("roster/")], [])


if __name__ == "__main__":
    unittest.main()
