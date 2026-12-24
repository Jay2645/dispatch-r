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
    def check(self, files, code="", code_file="yard/src/lib.rs"):
        with tempfile.TemporaryDirectory() as folder:
            shutil.copy(ROOT / "l10n.toml", folder)

            for name, text in files.items():
                path = Path(folder) / "crates" / "yard" / "i18n" / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")

            source = Path(folder) / "crates" / code_file
            source.parent.mkdir(parents=True)
            source.write_text(code, encoding="utf-8")

            command = [sys.executable, str(SCRIPT)]
            result = subprocess.run(command, cwd=folder, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout + result.stderr

    def assert_reported(self, files, reason, code=""):
        status, output = self.check(files, code)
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

    def test_a_message_that_the_code_uses_passes(self):
        status, output = self.check(AMERICAN | BRITISH, 'message("yard-title")')
        self.assertEqual((status, output), (0, ""))

    def test_a_key_in_the_code_that_no_file_has_is_reported(self):
        code = 'let title = message(\n    "yard-tilte",\n);'
        self.assert_reported(AMERICAN | BRITISH, "yard-tilte", code)

    def test_the_key_of_a_message_with_a_gap_is_checked(self):
        code = 'message_with("yard-tilte", &args)'
        self.assert_reported(AMERICAN | BRITISH, "uses the message yard-tilte", code)
        code = "message_with(KEY, &args)"
        self.assert_reported(AMERICAN | BRITISH, "calls message_with(KEY, &args).", code)

    def test_the_code_of_an_example_page_is_checked(self):
        code = 'message("yard-tilte")'
        status, output = self.check(AMERICAN | BRITISH, code, "yard/examples/yard.rs")
        self.assertEqual(status, 1, output)
        self.assertIn("yard-tilte", output)

    def test_a_key_without_quotes_is_reported(self):
        for key in ("KEY", 'format!("yard-{name}")'):
            self.assert_reported(AMERICAN | BRITISH, "crates/yard/src/lib.rs calls", f"message({key})")

    def test_the_function_that_looks_up_a_message_can_take_any_key(self):
        code = "message_with(key, &FluentArgs::new())"
        status, output = self.check(AMERICAN | BRITISH, code, "dispatchrr-web-shell/src/words.rs")
        self.assertEqual((status, output), (0, ""))

    def test_other_functions_can_take_any_key(self):
        code = "pub fn message(key: &str) {\n    texts.message(key)\n}\n"
        status, output = self.check(AMERICAN | BRITISH, code)
        self.assertEqual((status, output), (0, ""))

    def test_files_for_a_region_an_era_or_a_scale_can_differ(self):
        names = ["region-north-america", "region-north-america-1950s", "scale-n"]
        only_american = {f"en-US/{name}.ftl": "-turnout = Switch\n" for name in names}
        status, output = self.check(AMERICAN | BRITISH | only_american)
        self.assertEqual(status, 0, output)


if __name__ == "__main__":
    unittest.main()
