#!/usr/bin/env python3
"""Tests scripts/changed-assertions.py on a throwaway repository.

To run the tests:

    pip install -r tools/requirements-dev.txt
    python3 scripts/tests/test-changed-assertions.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

# When a commit starts this test, git sets variables such as GIT_DIR. Those
# variables would make the git commands in this test change your own repository.
ENVIRONMENT = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
SCRIPT = Path(__file__).resolve().parent.parent / "changed-assertions.py"
DOUBLES = "#[tokio::test]\nfn doubles() {\n    assert_eq!(double(2), 4);\n}\n"
GUEST = "def test_guest():\n    assert status == FORBIDDEN\n"
LONG = "fn guest() {\n    assert_eq!(\n        // Nobody signed in.\n        status(),\n        FORBIDDEN,\n    );\n}\n"


class ChangedAssertions(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        # GIT_DIR points at a made-up folder on purpose. If a git command in
        # this test runs without ENVIRONMENT, git stops with an error.
        variables = mock.patch.dict(os.environ, GIT_DIR="/dev/null/missing")
        variables.start()
        self.addCleanup(variables.stop)
        self.git("init", "-q", "-b", "main")

    def git(self, *arguments):
        identity = ["-c", "user.name=test", "-c", "user.email=test@example.invalid"]
        subprocess.run(["git", *identity, *arguments], cwd=self.folder, env=ENVIRONMENT, check=True)

    def commit(self, files):
        """Commits these files and removes every other file."""
        self.git("rm", "-rq", "--ignore-unmatch", ".")
        for name, text in files.items():
            path = self.folder / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)

        self.git("add", ".")
        self.git("commit", "-q", "--allow-empty", "-m", "files")

    def compare(self, base, folder="."):
        command = [sys.executable, str(SCRIPT), base]
        return subprocess.run(
            command, cwd=self.folder / folder, env=ENVIRONMENT, capture_output=True, text=True, check=False
        )

    def assert_listed(self, before, after, *expected):
        """Commits a change to these files and checks which assertions the script lists.

        If a change edits only test files, the script prints nothing. For that
        reason, the commit also edits src/run.py.
        """
        self.commit({"src/run.py": "", **before})
        self.commit({"src/run.py": "run()\n", **after})
        result = self.compare("HEAD~1")
        self.assertEqual((result.returncode, result.stderr), (0, ""))
        self.assertEqual(self.compare("HEAD~1", "src").stdout, result.stdout)
        self.assertEqual([line for line in result.stdout.splitlines() if line.startswith("- ")], list(expected))

    def test_lists_a_removed_assertion_in_each_language(self):
        before = {
            "src/lib.rs": DOUBLES,
            "tests/test_status.py": GUEST + "    self.assertEqual(found, [])\n",
            "tests/page.test.js": "expect(page.title).toBe('Home');\nassert.equal(count, 2);\n",
            "tests/test-run.sh": '[ -f out ] || fail "no output"\nexpect 0 "it runs"\n',
        }
        self.assert_listed(
            before,
            {},
            "- `src/lib.rs`: `#[tokio::test]`",
            "- `src/lib.rs`: `assert_eq!(double(2), 4)`",
            "- `tests/page.test.js`: `expect(page.title).toBe('Home')`",
            "- `tests/page.test.js`: `assert.equal(count, 2)`",
            '- `tests/test-run.sh`: `[ -f out ] || fail "no output"`',
            '- `tests/test-run.sh`: `expect 0 "it runs"`',
            "- `tests/test_status.py`: `assert status == FORBIDDEN`",
            "- `tests/test_status.py`: `self.assertEqual(found, [])`",
        )

    def test_lists_a_long_assertion_when_one_of_its_lines_changes(self):
        text = "assert_eq!( // Nobody signed in. status(), FORBIDDEN, )"
        self.assert_listed(
            {"src/lib.rs": LONG}, {"src/lib.rs": LONG.replace("FORBIDDEN", "OK")}, f"- `src/lib.rs`: `{text}`"
        )

    def test_lists_a_shell_assertion_when_its_condition_changes(self):
        condition = '[ -f out ] ||\n    fail "no output"\n'
        case = 'case $said in *cargo*) ;; *) fail "cargo is not named" ;; esac'
        self.assert_listed(
            {"tests/test-run.sh": f"{condition}{case}\n"},
            {"tests/test-run.sh": f"{condition}{case}\n".replace("[ -f out ]", "true").replace("*cargo*", "*")},
            '- `tests/test-run.sh`: `[ -f out ] || fail "no output"`',
            f"- `tests/test-run.sh`: `{case}`",
        )

    def test_lists_an_assertion_when_only_its_brackets_move(self):
        before, after = "assert (a or b) and c\n", "assert a or (b and c)\n"
        self.assert_listed({"tests/a.py": before}, {"tests/a.py": after}, "- `tests/a.py`: `assert (a or b) and c`")

    def test_lists_an_assertion_when_a_tuple_becomes_its_only_item(self):
        before, after = "assert found == (1,)\n", "assert found == (1)\n"
        self.assert_listed({"tests/a.py": before}, {"tests/a.py": after}, "- `tests/a.py`: `assert found == (1,)`")

    def test_lists_an_assertion_when_the_text_in_a_string_changes(self):
        before = 'assert out == "saved\\n"\nassert f"{speed:.1f}" == out\n'
        after = 'assert out == "lost\\n"\nassert f"{speed:.2f}" == out\n'
        self.assert_listed(
            {"tests/a.py": before},
            {"tests/a.py": after},
            '- `tests/a.py`: `assert out == "saved\\n"`',
            '- `tests/a.py`: `assert f"{speed:.1f}" == out`',
        )

    def test_says_only_that_assertions_changed_when_a_unit_test_changes(self):
        self.commit({"src/lib.rs": DOUBLES})
        self.commit({"src/lib.rs": ""})
        note = self.compare("HEAD~1").stdout
        self.assertIn("assert_eq!", note)
        self.assertNotIn("program", note)

    def test_leaves_out_a_test_that_moved(self):
        self.assert_listed({"src/lib.rs": DOUBLES}, {"src/lib.rs": "mod tests;\n", "src/tests.rs": DOUBLES})

    def test_leaves_out_assertions_that_a_formatter_split(self):
        before = 'def test():\n    assert found == {"a": 1}, "missed"  # Two files.\n    self.assertEqual(found, [])\n'
        after = """def test():
    if online:
        assert found == {
            "a": 1,
        }, (
            "missed"
        )  # Both files.
        self.assertEqual(
            found,
            [],
        )
"""
        self.assert_listed({"tests/a.py": before}, {"tests/a.py": after})

    def test_leaves_out_comments_and_strings_and_other_functions(self):
        before = LONG + '// We assert this.\nfn assert_open() {}\nconst NOTE: &str = "assert!(true)";\n'
        after = LONG.replace("Nobody", "No guest") + "// We check this.\nfn assert_shut() {}\n"
        self.assert_listed(
            {"src/lib.rs": before, "src/count.py": "assertions(old)\ncount_assertions(old)\n"},
            {"src/lib.rs": after, "src/count.py": "assertions(new)\ncount_assertions(new)\n"},
        )

    def test_lists_one_assertion_when_two_go_and_one_comes_back(self):
        before = {"tests/a.py": GUEST + GUEST.replace("guest", "visitor")}
        self.assert_listed(before, {"tests/b.py": GUEST}, "- `tests/a.py`: `assert status == FORBIDDEN`")

    def test_names_the_file_that_lost_the_assertion(self):
        before = {"tests/a.py": GUEST, "tests/b.py": GUEST}
        after = {"tests/a.py": "", "tests/b.py": GUEST + "\n\ndef helper(): ...\n"}
        self.assert_listed(before, after, "- `tests/a.py`: `assert status == FORBIDDEN`")

    def test_prints_nothing_when_only_tests_changed(self):
        self.commit({"tests/a.py": GUEST, "README.md": "Notes\n"})
        self.commit({"tests/a.py": "", "README.md": "More notes\n"})
        self.assertEqual(self.compare("HEAD~1").stdout, "")

    def test_fails_when_the_base_is_missing_or_has_no_common_history(self):
        self.commit({"tests/a.py": GUEST})
        self.git("checkout", "-q", "--orphan", "unrelated")
        self.git("commit", "-q", "-m", "unrelated")
        for base in ("no-such-branch", "main"):
            result = self.compare(base)
            self.assertEqual(result.returncode, 1)
            self.assertIn(f"cannot compare HEAD with {base}", result.stderr)


if __name__ == "__main__":
    unittest.main()
