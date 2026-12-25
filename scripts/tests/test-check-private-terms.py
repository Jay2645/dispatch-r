#!/usr/bin/env python3
"""Tests scripts/check-private-terms.py on throwaway repositories.

python3 scripts/tests/test-check-private-terms.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-private-terms.py"
# Git sets these for a hook run during a commit; a test that passed them on would write to the
# real commit's index from its throwaway repository.
OUTER_GIT_VARIABLES = ("GIT_INDEX_FILE", "GIT_DIR", "GIT_WORK_TREE", "GIT_OBJECT_DIRECTORY", "GIT_COMMON_DIR")
CLEAN_ENV = {k: v for k, v in os.environ.items() if k not in (*OUTER_GIT_VARIABLES, "DISPATCH_R_PRIVATE_TERMS")}
LIST = "Words that must not appear.\n\n---\nQuillfeather\nBadger Hollow 31\n10.0.\nInkWell\nquill_pen\n"


class PrivateTerms(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.repo = Path(self.folder.name)
        subprocess.run(["git", "init", "-q", str(self.repo)], check=True, env=CLEAN_ENV)
        self.write(".gitignore", "*.local.md\n")
        self.write("docs/process/private-terms.local.md", LIST)
        self.write(
            "Cargo.toml",
            'repository = "https://example.com/quillfeather/trains"\nmirror = "https://example.org/quillfeather/copy"\n',
        )

    def tearDown(self):
        self.folder.cleanup()

    def write(self, name, text):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def run_check(self, *args, environment=None):
        env = {**CLEAN_ENV, **(environment or {})}
        command = [sys.executable, str(SCRIPT), *args]
        return subprocess.run(command, cwd=self.repo, capture_output=True, text=True, env=env, check=False).returncode

    def assert_reported(self, text, name="data.rs"):
        self.write(name, text)
        subprocess.run(["git", "add", name], cwd=self.repo, check=True, env=CLEAN_ENV)
        self.assertEqual(self.run_check(), 1, f"{text!r} in {name} was not reported")

    def assert_passes(self, text, name="data.rs"):
        self.write(name, text)
        self.assertEqual(self.run_check(), 0, f"{text!r} in {name} was reported")

    def test_a_listed_word_is_reported_in_any_case(self):
        for text in ("Quillfeather", "QUILLFEATHER", "quillfeather"):
            self.assert_reported(f"owner = {text}\n")

    def test_a_listed_word_inside_a_longer_word_is_not_reported(self):
        self.assert_passes("owner = Quillfeathers\n")

    def test_a_listed_word_inside_an_identifier_is_reported(self):
        for text in (
            "quillfeather_layout",
            "QUILLFEATHER_HOST",
            "quillfeatherLayout",
            "quillfeather2",
            "INKWELLLayout",
        ):
            self.assert_reported(f"let x = {text};\n")

    def test_a_listed_word_with_a_capital_or_underscore_is_reported_however_written(self):
        for text in ("InkWell", "inkwell", "INKWELL", "ink_well", "quill_pen", "quillPen", "QUILL_PEN"):
            self.assert_reported(f"let x = {text};\n")

    def test_a_listed_phrase_is_reported_however_joined(self):
        for text in ("Badger Hollow 31", "badger_hollow_31", "BadgerHollow31", "badgerHollow31"):
            self.assert_reported(f"place = {text}\n")

    def test_a_listed_prefix_is_reported_anywhere(self):
        self.assert_reported("host = 10.0.0.7\n")

    def test_a_number_on_the_list_is_not_found_inside_a_hash(self):
        self.write("docs/process/private-terms.local.md", LIST + "4471\n")
        self.assert_passes("sha = deadbeef4471cafe\n")
        self.assert_reported("user = quill_4471\n")

    def test_a_link_is_checked_by_the_path_it_holds(self):
        (self.repo / "link").symlink_to("/srv/10.0.0.7/layout")
        self.assertEqual(self.run_check(), 1)

    def test_a_file_whose_name_is_not_utf8_is_still_read(self):
        (self.repo / os.fsdecode(b"name\xff.txt")).write_text("owner = Quillfeather\n", encoding="utf-8")
        self.assertEqual(self.run_check(), 1)

    def test_a_tracked_file_deleted_from_the_folder_is_skipped(self):
        self.write("gone.txt", "nothing here\n")
        subprocess.run(["git", "add", "gone.txt"], cwd=self.repo, check=True, env=CLEAN_ENV)
        (self.repo / "gone.txt").unlink()
        self.assertEqual(self.run_check(), 0)

    def test_a_submodule_is_skipped(self):
        railroad = self.repo / "railroad"
        commit = ["git", "-c", "user.name=a", "-c", "user.email=a@example.com", "commit", "-q", "--allow-empty"]
        subprocess.run(["git", "init", "-q", str(railroad)], check=True, env=CLEAN_ENV)
        subprocess.run([*commit, "-m", "Empty"], cwd=railroad, check=True, env=CLEAN_ENV)
        subprocess.run(["git", "add", "railroad"], cwd=self.repo, check=True, env=CLEAN_ENV)
        self.write("railroad/owner.txt", "Quillfeather\n")
        self.assertEqual(self.run_check(), 0)

    def test_a_listed_word_in_a_file_name_is_reported(self):
        self.assert_reported("nothing\n", name="notes-quillfeather.txt")

    def test_the_repository_address_may_carry_a_word_but_not_its_line(self):
        self.assert_passes("See https://example.com/quillfeather/trains for more.\n", name="notes.md")
        self.assert_reported("See https://example.com/quillfeather/trains, by Badger Hollow 31\n", name="notes.md")

    def test_the_mirror_address_may_carry_a_word_but_not_its_line(self):
        self.assert_passes("See https://example.org/quillfeather/copy for more.\n", name="notes.md")
        self.assert_reported("See https://example.org/quillfeather/copy, by Badger Hollow 31\n", name="notes.md")

    def test_a_license_copyright_line_may_carry_a_word(self):
        self.assert_passes("Copyright 2026 Quillfeather\n", name="LICENSE-MIT")
        self.assert_reported("Made by Quillfeather\n", name="LICENSE-MIT")

    def test_a_commit_message_is_checked(self):
        self.write("message.txt", "Add the roster\n\nThanks to Quillfeather.\n")
        self.assertEqual(self.run_check("--message", "message.txt"), 1)
        self.write("message.txt", "Add the roster\n\n#12 reported by Quillfeather\n")
        self.assertEqual(self.run_check("--message", "message.txt"), 1)
        self.write("message.txt", "Link https://example.com/quillfeather/trains/issues/4\n")
        self.assertEqual(self.run_check("--message", "message.txt"), 0)
        scissors = "# " + "-" * 24 + " >8 " + "-" * 24
        self.write("message.txt", f"Remove a name\n{scissors}\n-owner = Quillfeather\n")
        self.assertEqual(self.run_check("--message", "message.txt"), 0)

    def test_a_list_named_by_the_environment_is_used(self):
        with tempfile.TemporaryDirectory() as other:
            outside = Path(other) / "terms.md"
            outside.write_bytes(b"Notes\r\n---\r\nAttic\r\n")
            self.write("notes.md", "A shelf in the attic.\n")
            self.assertEqual(self.run_check(environment={"DISPATCH_R_PRIVATE_TERMS": str(outside)}), 1)

    def test_a_list_that_cannot_be_read_is_an_error(self):
        missing = {"DISPATCH_R_PRIVATE_TERMS": str(self.repo / "missing.md")}
        self.assertEqual(self.run_check(environment=missing), 2)
        self.write("docs/process/private-terms.local.md", "Quillfeather\n")
        self.assertEqual(self.run_check(), 2)

    def test_a_list_that_is_not_utf8_is_an_error(self):
        (self.repo / "docs/process/private-terms.local.md").write_bytes(b"---\nCaf\xe9\n")
        self.assertEqual(self.run_check(), 2)

    def test_with_no_list_nothing_is_searched(self):
        (self.repo / "docs/process/private-terms.local.md").unlink()
        self.assert_passes("owner = Quillfeather\n")


if __name__ == "__main__":
    unittest.main()
