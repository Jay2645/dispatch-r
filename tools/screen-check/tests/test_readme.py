"""The README must agree with the code. Its table of checks must match the one
generated from CHECKS. Its code blocks may name only checks that exist. No browser is needed.

    python -m unittest discover tools/screen-check/tests
"""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from screencheck import checklist

README = (Path(__file__).resolve().parent.parent / "README.md").read_text(encoding="utf-8")
CHECKS_OPTION = re.compile(r"--(?:checks|skip)[ =]([a-z0-9,:-]+)")


class Readme(unittest.TestCase):
    def test_the_table_of_checks_is_the_generated_one(self):
        start, end = "<!-- checks-table:start -->\n", "\n<!-- checks-table:end -->"
        table = README.split(start, 1)[1].split(end, 1)[0]
        self.assertEqual(table, checklist.markdown_table())

    def test_every_check_has_a_wcag_entry(self):
        self.assertEqual(set(checklist.CHECKS), set(checklist.WCAG))

    def test_checks_named_in_code_blocks_exist(self):
        blocks = re.findall(r"```.*?```", README, re.DOTALL)
        named = {name for block in blocks for match in CHECKS_OPTION.findall(block) for name in match.split(",")}
        unknown = {name for name in named if name.split(":")[0] not in checklist.CHECKS}
        self.assertEqual(unknown, set())


if __name__ == "__main__":
    unittest.main()
