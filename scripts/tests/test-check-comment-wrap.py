#!/usr/bin/env python3
"""Tests scripts/check-comment-wrap.py: python3 scripts/tests/test-check-comment-wrap.py"""

import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-comment-wrap.py"
EIGHTY = "// " + "word " * 14 + "the end"


class CommentWrap(unittest.TestCase):
    def check(self, source):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lib.rs"
            path.write_text(source, encoding="utf-8")
            command = [sys.executable, str(SCRIPT), str(path)]
            result = subprocess.run(command, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout

    def assert_reported(self, source, reason):
        status, output = self.check(source)
        self.assertEqual(status, 1, f"{source!r} was not reported")
        self.assertIn(reason, output)

    def assert_passes(self, source):
        status, output = self.check(source)
        self.assertEqual(status, 0, output)

    def test_a_line_ending_at_column_80_passes(self):
        self.assertEqual(len(EIGHTY), 80)
        self.assert_passes(EIGHTY + "\n")

    def test_a_line_past_column_80_is_reported(self):
        self.assert_reported(EIGHTY + "s\n", "past column 80")

    def test_indentation_counts_toward_column_80(self):
        self.assert_reported("fn f() {\n    " + EIGHTY + "\n}\n", "past column 80")

    def test_an_indented_comment_filled_at_column_80_passes(self):
        words = "Long address 0 can be encoded, but it is refused by every constructor that reads"
        filled = textwrap.fill(words + " a number from a person.", 80, initial_indent="    /// ")
        self.assert_passes("impl A {\n" + filled.replace("\n", "\n    /// ") + "\n}\n")

    def test_a_line_past_column_80_in_a_paragraph_is_reported(self):
        source = (
            "/// A prefix, such as `home:`, that can start a path setting. Each one stands for a folder JMRI\n"
            "/// knows.\n"
        )
        self.assert_reported(source, "past column 80")

    def test_a_line_broken_early_is_reported(self):
        source = (
            "// JMRI uses a computer's own user-files setting only when the shared setting\n"
            "// does not start with `profile:` (see the section\n"
            '// "The folder" in docs/reference/jmri-inventory-files.md).\n'
        )
        self.assert_reported(source, '"The" fits on it')

    def test_a_filled_paragraph_passes(self):
        source = (
            "/// A prefix, such as `home:`, that can start a path setting. Each one stands\n"
            "/// for a folder JMRI knows.\n"
        )
        self.assert_passes(source)

    def test_a_long_link_on_its_own_line_passes(self):
        self.assert_passes("// See\n// https://example.com/" + "a" * 80 + "\n")

    def test_a_list_item_continued_past_column_80_is_reported(self):
        self.assert_reported("/// - first item with some words\n///   " + "word " * 20 + "\n", "past column 80")

    def test_a_list_item_broken_early_is_reported(self):
        self.assert_reported("/// - first\n///   item continues here\n", '"item" fits on it')

    def test_prose_after_a_code_block_is_checked(self):
        self.assert_reported("/// ```\n/// let a = 1;\n/// ```\n/// short\n/// line\n", '"line" fits on it')

    def test_a_number_sign_inside_prose_is_not_a_heading(self):
        self.assert_reported("/// short\n/// #42 is the issue\n", '"#42" fits on it')

    def test_tables_links_quotes_and_indented_lines_are_kept_as_written(self):
        source = (
            "/// [a]: https://example.com/" + "a" * 90 + "\n"
            "/// | Column | " + "Another column | " * 5 + "\n"
            "/// > A quote.\n"
            "/// > More of it.\n"
            "// Byte layout:\n"
            "//   0: opcode\n"
            "//   1: address, with a note long enough to run well past column eighty here\n"
            "///     let a = 1;\n"
        )
        self.assert_passes(source)

    def test_lists_headings_and_code_blocks_start_new_paragraphs(self):
        source = (
            "/// # Errors\n"
            "/// Fails.\n"
            "///\n"
            "/// Returns an error:\n"
            "/// - when the file is bad.\n"
            "/// [a]: https://example.com/a\n"
            "/// [b]: https://example.com/b\n"
            "///\n"
            "/// ```\n"
            "/// let folders = ProfileFolders::from_properties(shared_settings, Some(computer_settings));\n"
            "/// let x = 1;\n"
            "/// ```\n"
        )
        self.assert_passes(source)


if __name__ == "__main__":
    unittest.main()
