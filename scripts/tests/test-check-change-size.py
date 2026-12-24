#!/usr/bin/env python3
"""Tests scripts/check-change-size.py on a throwaway repository.

To run the tests:

    python3 scripts/tests/test-check-change-size.py

"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

# When a commit starts this test, git sets variables such as GIT_DIR. Those
# variables would make the git commands in this test change your own repository.
ENVIRONMENT = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
SCRIPT = Path(__file__).resolve().parent.parent / "check-change-size.py"
CODE = "crates/a/src/lib.rs"


def lines(count, start=0):
    return "".join(f"// {number}\n" for number in range(start, start + count))


class ChangeSize(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.git("init", "-q", "-b", "main")
        self.write("Cargo.toml", '[workspace]\nmembers = ["crates/a"]\n')
        self.write("crates/a/Cargo.toml", '[package]\nname = "a"\nversion = "0.0.0"\n')
        self.write(CODE, "")
        self.commit()

    def git(self, *arguments):
        identity = ["-c", "user.name=test", "-c", "user.email=test@example.invalid"]
        return subprocess.run(
            ["git", *identity, *arguments], cwd=self.folder, env=ENVIRONMENT, check=True, capture_output=True, text=True
        ).stdout.strip()

    def write(self, name, text):
        path = self.folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        self.git("add", name)

    def commit(self):
        self.git("commit", "-q", "-m", "change")

    def status(self, *arguments):
        command = [sys.executable, str(SCRIPT), *arguments]
        done = subprocess.run(command, cwd=self.folder, env=ENVIRONMENT, check=False, capture_output=True)
        return done.returncode

    def test_the_limit_is_400_lines(self):
        for count, status in ((400, 0), (401, 1)):
            with self.subTest(count=count):
                self.write(CODE, lines(count))
                self.assertEqual(self.status(), status)

    def test_every_kind_of_shipped_file_counts(self):
        for name in ("crates/a/src/a.css", "crates/a/assets/a.js", "crates/a/index.html"):
            with self.subTest(name=name):
                self.write(name, lines(401))
                self.assertEqual(self.status(), 1)
                self.git("rm", "-qf", name)

    def test_text_tests_tools_and_generated_files_do_not_count(self):
        self.write(".gitattributes", "crates/a/src/names.rs linguist-generated\n")
        for name in (
            "README.md",
            "crates/a/i18n/en-US/a.ftl",
            "crates/a/tests/a.rs",
            "crates/a/tests/layouts/a.xml",
            "crates/a/benches/a.rs",
            "scripts/check.py",
            "tools/x/page.js",
            "Cargo.lock",
            "crates/a/src/names.rs",
        ):
            self.write(name, lines(900))
        self.assertEqual(self.status(), 0)

    def test_removed_lines_count(self):
        self.write(CODE, lines(300))
        self.commit()
        self.write(CODE, lines(101, start=1000))
        self.assertEqual(self.status(), 1)

    def test_a_branch_is_measured_from_where_it_left(self):
        self.git("switch", "-qc", "work")
        for name in ("crates/a/src/a.css", "crates/a/src/b.css"):
            self.write(name, lines(201))
            self.commit()
        self.assertEqual(self.status("main"), 1)
        self.assertEqual(self.status("HEAD~1"), 0)

    def test_a_change_staged_on_another_is_measured_from_its_tree(self):
        self.write("crates/a/src/a.css", lines(300))
        lower = self.git("write-tree")
        self.write("crates/a/src/b.css", lines(300))
        self.assertEqual(self.status("--cached", lower), 0)
        self.assertEqual(self.status(), 1)

    def test_the_test_module_of_a_rust_file_does_not_count(self):
        module = "#[cfg(test)]\nmod tests {\n    // note\n\n" + lines(500) + "}\n"
        self.write(CODE, lines(100) + module)
        tree = self.git("rev-parse", "HEAD^{tree}")
        for arguments in ((), ("--cached", tree)):
            with self.subTest(arguments=arguments):
                self.assertEqual(self.status(*arguments), 0)
        self.commit()
        self.assertEqual(self.status("HEAD~1"), 0)

    def test_code_above_a_test_module_counts(self):
        self.write(CODE, lines(401) + "#[cfg(test)]\nmod tests {}\n")
        self.assertEqual(self.status(), 1)

    def test_lines_removed_from_a_test_module_do_not_count(self):
        self.write(CODE, "#[cfg(test)]\n#[allow(unused)]\nmod tests {\n" + lines(500) + "}\n")
        self.commit()
        self.write(CODE, "#[cfg(test)]\nmod tests {}\n")
        self.assertEqual(self.status(), 0)


if __name__ == "__main__":
    unittest.main()
