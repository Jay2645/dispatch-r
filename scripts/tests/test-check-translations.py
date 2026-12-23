#!/usr/bin/env python3
"""Tests scripts/check-translations.py: pre-commit run translations-tests --all-files"""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SCRIPT = ROOT / "scripts" / "check-translations.py"
AMERICAN = {"en-US/yard.ftl": "yard-title = Yard\nyard-turnout = Turnout\n"}
BRITISH = {"en-GB/yard.ftl": "yard-title = Yard\nyard-turnout = Points\n"}


class Translations(unittest.TestCase):
    def check(self, files):
        with tempfile.TemporaryDirectory() as folder:
            shutil.copy(ROOT / "l10n.toml", folder)

            for name, text in files.items():
                path = Path(folder) / "crates" / "yard" / "i18n" / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")

            command = [sys.executable, str(SCRIPT)]
            result = subprocess.run(command, cwd=folder, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout + result.stderr

    def assert_reported(self, files, reason):
        status, output = self.check(files)
        self.assertEqual(status, 1, output)
        self.assertIn(reason, output)

    def test_a_complete_language_passes(self):
        status, output = self.check(AMERICAN | BRITISH)
        self.assertEqual((status, output), (0, ""))

    def test_a_missing_message_is_reported(self):
        self.assert_reported(AMERICAN | {"en-GB/yard.ftl": "yard-title = Yard\n"}, "+yard-turnout")

    def test_a_missing_file_is_reported(self):
        self.assert_reported(AMERICAN, "yard.ftl")

    def test_a_message_that_american_english_no_longer_has_is_reported(self):
        old = BRITISH["en-GB/yard.ftl"] + "yard-signal = Signal\n"
        self.assert_reported(AMERICAN | {"en-GB/yard.ftl": old}, "-yard-signal")

    def test_a_mistake_in_a_file_is_reported(self):
        broken = "yard-title = Yard\nyard-turnout = { $name\n"
        self.assert_reported(AMERICAN | {"en-GB/yard.ftl": broken}, "yard-turnout")

    def test_a_language_that_is_not_listed_is_reported(self):
        self.assert_reported(AMERICAN | BRITISH | {"de/yard.ftl": ""}, "de has text files")

    def test_files_for_a_region_an_era_or_a_scale_can_differ(self):
        names = ["region-north-america", "region-north-america-1950s", "scale-n"]
        only_american = {f"en-US/{name}.ftl": "-turnout = Switch\n" for name in names}
        status, output = self.check(AMERICAN | BRITISH | only_american)
        self.assertEqual(status, 0, output)


if __name__ == "__main__":
    unittest.main()
