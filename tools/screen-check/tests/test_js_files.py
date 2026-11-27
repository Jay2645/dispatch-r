"""The js/ files are merged into one object, so a name used in two files would silently replace one with
the other. No browser is needed.

    python -m unittest discover tools/screen-check/tests
"""

import re
import unittest
from collections import defaultdict
from pathlib import Path

JS = Path(__file__).resolve().parent.parent / "js"
TOP_LEVEL_KEY = re.compile(r"^  (?:async )?([A-Za-z_][A-Za-z0-9_]*)\s*(?:\(|:)", re.MULTILINE)


class JsFiles(unittest.TestCase):
    def test_no_top_level_name_appears_in_two_files(self):
        where = defaultdict(list)
        for path in sorted(JS.glob("*.js")):
            for name in TOP_LEVEL_KEY.findall(path.read_text(encoding="utf-8")):
                where[name].append(path.name)
        twice = {name: files for name, files in where.items() if len(files) > 1}
        self.assertEqual(twice, {})


if __name__ == "__main__":
    unittest.main()
