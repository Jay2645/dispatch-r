#!/usr/bin/env python3
"""Tests scripts/rename.py in a throwaway repository.

python3 scripts/tests/test-rename.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "rename.py"
# If a git hook runs these tests, variables such as GIT_DIR make git work in this
# repository instead of the repository that a test makes, so the tests remove them.
ENVIRONMENT = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}


class Rename(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.git("init", "-q")

    def git(self, *arguments):
        command = ["git", "-c", "user.name=test", "-c", "user.email=test@example.invalid", *arguments]
        done = subprocess.run(command, cwd=self.folder, env=ENVIRONMENT, capture_output=True, text=True, check=True)
        return done.stdout.strip()

    def write(self, name, text):
        file = self.folder / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")

    def read(self, name):
        return (self.folder / name).read_text(encoding="utf-8")

    def commit(self, files=None):
        for name, text in (files or {}).items():
            self.write(name, text)
        self.git("add", "--all")
        self.git("commit", "-qm", "change")
        return self.git("rev-parse", "HEAD")

    def run_script(self, *arguments):
        command = [sys.executable, SCRIPT, *arguments]
        return subprocess.run(command, cwd=self.folder, env=ENVIRONMENT, capture_output=True, text=True, check=False)

    def rename(self, *arguments):
        done = self.run_script(*arguments)
        self.assertEqual(done.returncode, 0, done.stderr)

    def cargo(self, *arguments):
        command = ["cargo", *arguments, "--offline", "--quiet"]
        done = subprocess.run(command, cwd=self.folder, env=ENVIRONMENT, capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 0, done.stderr)

    def assert_becomes(self, name, old, new):
        self.commit({name: old})
        self.rename("app")
        self.assertEqual(self.read(name), new)

    def test_the_app_gets_its_new_name(self):
        self.assert_becomes("words.ftl", "title = Find - Dispatch-R\n", "title = Find - Rail Kitten\n")

    def test_addresses_folders_and_settings_keep_the_old_name(self):
        kept = (
            "https://github.com/Dispatch-R/dispatch-r\nhttps://tangled.org/someone/Dispatch-R\n"
            "Club.jmri/dispatch-r/layout.json\ngit config dispatchr.agent true\n"
        )
        self.commit({"kept.txt": kept, "other.txt": "Dispatch-R\n"})
        self.rename("app")
        self.assertEqual(self.read("kept.txt"), kept)

    def test_a_link_to_a_heading_follows_the_heading(self):
        self.assert_becomes(
            "a.md",
            "[Run it](#run-dispatch-r-in-a-container)\n\n## Run Dispatch-R in a container\n",
            "[Run it](#run-rail-kitten-in-a-container)\n\n## Run Rail Kitten in a container\n",
        )

    def test_a_rust_comment_is_wrapped_again(self):
        self.assert_becomes(
            "a.rs",
            "/// Reads the names of the cars in the layout's folder. Then Dispatch-R shows them\n"
            "/// on the screen.\nfn read() {}\n",
            "/// Reads the names of the cars in the layout's folder. Then Rail Kitten shows\n"
            "/// them on the screen.\nfn read() {}\n",
        )

    def test_each_comment_of_a_file_is_wrapped_again(self):
        old = "/// Reads the names of the cars in the layout's folder. Then Dispatch-R shows them.\n"
        new = "/// Reads the names of the cars in the layout's folder. Then Rail Kitten shows\n/// them.\n"
        self.assert_becomes(
            "a.rs",
            f"{old}fn a() {{}}\n\n/// Dispatch-R.\nfn b() {{}}\n",
            f"{new}fn a() {{}}\n\n/// Rail Kitten.\nfn b() {{}}\n",
        )

    def test_a_rust_list_item_keeps_its_indentation(self):
        self.assert_becomes(
            "a.rs",
            "//! - Reads the names of the cars in the folder of the layout. Dispatch-R shows\n//!   them.\n",
            "//! - Reads the names of the cars in the folder of the layout. Rail Kitten shows\n//!   them.\n",
        )
        self.assert_becomes(
            "b.rs",
            "//! - Reads the names of the cars in the folder of the layouts. Dispatch-R shows\n//!   them.\n",
            "//! - Reads the names of the cars in the folder of the layouts. Rail Kitten\n//!   shows them.\n",
        )

    def test_words_that_no_longer_fit_in_a_document_move_down(self):
        long = "The server reads the names of the cars in the folder of the layout. Dispatch-R a"
        new = "The server reads the names of the cars in the folder of the layout. Rail Kitten"
        self.assertEqual(len(long), 80)
        self.assert_becomes("join.md", f"{long}\nb.\n\nEnd.\n", f"{new}\na b.\n\nEnd.\n")
        self.assert_becomes("new-line.md", f"{long}\n\nEnd.\n", f"{new}\na\n\nEnd.\n")
        self.assert_becomes("last.md", long, f"{new}\na")
        self.assert_becomes("list.md", f"- {long[2:]}\n- b\n", f"- {new[2:]}\n  a\n- b\n")
        code = f"```\n{long}\n```\n"
        new_code = code.replace("Dispatch-R", "Rail Kitten")
        self.assert_becomes("code.md", f"{long}\n{code}{long}\n", f"{new}\na\n{new_code}{new}\na\n")
        self.assert_becomes("before-a-list.md", f"{long}\n- b\n", f"{new}\na\n- b\n")
        two = "Dispatch-R reads the names of the cars in the folder of the layout. Dispatch-R a"
        full = "Rail Kitten reads the names of the cars in the folder of the layout. Rail Kitten"
        self.assertEqual(len(full), 80)
        second = long.replace("Dispatch-R", "The server")
        self.assert_becomes("both.md", f"{long}\n{second}\n", f"{new}\na {second[:-2]}\na\n")
        self.assert_becomes("full.md", f"{two}\n", f"{full}\na\n")
        self.assert_becomes("comment.toml", f"# {long[2:]}\n# b\n", f"# {new[2:]}\n# a b\n")

    def test_lines_that_cannot_wrap_stay_whole(self):
        long = "The server reads the names of the cars in the folder of the layout. Dispatch-R a"
        text = f"| {long} |\n\n# {long}\n\n```text\n{long}\n```\n"
        self.assert_becomes("a.md", text, text.replace("Dispatch-R", "Rail Kitten"))

    def test_only_the_named_files_change(self):
        self.commit({"docs/a.md": "Dispatch-R\n", "b.md": "Dispatch-R\n"})
        self.rename("app", "docs")
        self.assertEqual((self.read("docs/a.md"), self.read("b.md")), ("Rail Kitten\n", "Dispatch-R\n"))

    def test_a_dry_run_changes_nothing(self):
        self.commit({"a.md": "Dispatch-R\n"})
        self.assertIn("-Dispatch-R\n+Rail Kitten", self.run_script("app", "--dry-run").stdout)
        self.assertEqual(self.read("a.md"), "Dispatch-R\n")

    def test_changes_that_are_not_committed_stop_the_script(self):
        self.commit({"a.md": "Dispatch-R\n"})
        self.write("a.md", "Dispatch-R has a new sentence.\n")
        self.assertEqual(self.run_script("app").returncode, 1)
        self.assertEqual(self.read("a.md"), "Dispatch-R has a new sentence.\n")

    def test_an_error_from_git_is_shown(self):
        self.commit({"a.md": "Dispatch-R\n"})
        done = self.run_script("app", "--check", "HEAD", "no-such-commit")
        self.assertEqual(done.returncode, 1)
        self.assertIn("fatal: Needed a single revision", done.stderr)
        self.assertNotIn("Traceback", done.stderr)

    def test_the_folders_and_the_wording_rules_get_their_new_names(self):
        self.commit(
            {
                ".vale/DispatchR/more/A.yml": "a\n",
                ".vale/DispatchR/more/B.yml": "b\n",
                ".vale.ini": "BasedOnStyles = DispatchR\n",
            }
        )
        self.rename("wording-rules")
        self.assertEqual(self.git("ls-files"), ".vale.ini\n.vale/RailKitten/more/A.yml\n.vale/RailKitten/more/B.yml")
        self.assertEqual(self.read(".vale.ini"), "BasedOnStyles = RailKitten\n")
        self.assertFalse((self.folder / ".vale/DispatchR").exists())

    def test_a_renamed_crate_still_compiles(self):
        package = '[package]\nname = "{}"\nversion = "0.0.1"\nedition = "2024"\n'
        self.commit(
            {
                "Cargo.toml": '[workspace]\nmembers = ["crates/*"]\nresolver = "3"\n',
                "crates/dispatchrr-core/Cargo.toml": package.format("dispatchrr-core"),
                "crates/dispatchrr-core/src/lib.rs": "pub struct Car;\n",
                "crates/loconet/Cargo.toml": package.format("loconet")
                + '\n[dependencies]\ndispatchrr-core = { path = "../dispatchrr-core" }\nomrif = { path = "../omrif" }\n',
                "crates/loconet/src/lib.rs": "use dispatchrr_core::Car;\nuse omrif::Yard;\n\npub type Both = (Car, Yard);\n",
                "crates/omrif/Cargo.toml": package.format("omrif"),
                "crates/omrif/src/lib.rs": "pub struct Yard;\n",
            }
        )
        self.cargo("generate-lockfile")
        base = self.commit()
        self.rename("crates")
        self.assertFalse((self.folder / "crates/dispatchrr-core").exists())
        # `cargo fmt` sorts these two lines again, because the new name comes after "omrif".
        self.assertIn("use omrif::Yard;\nuse railkitten_core::Car;\n", self.read("crates/loconet/src/lib.rs"))
        self.cargo("check")
        # If the names in Cargo.lock were out of order, cargo would change the file.
        self.assertEqual(self.git("diff", "--name-only"), "")
        self.git("commit", "-qm", "rename")
        self.assertEqual(
            self.run_script("crates", "--check", base, "HEAD").stdout, "The commit changes only the name.\n"
        )

    def test_a_page_that_someone_built_stops_the_script(self):
        self.commit(
            {".gitignore": "dist/\n", "crates/dispatchrr-web/page.rs": "// Dispatch-R\n", "crates/omrif/page.rs": ""}
        )
        self.write("crates/dispatchrr-web/dist/page.html", "")
        self.write("crates/omrif/dist/page.html", "")
        done = self.run_script("crates")
        self.assertEqual(done.returncode, 1)
        self.assertIn("the old name:\ncrates/dispatchrr-web/dist/\nMove them", done.stderr)
        self.assertEqual(self.git("status", "--porcelain"), "")
        self.rename("app")

    def check_after(self, **changes):
        """Changes the name, makes the edits that the test asks for, commits, and runs `--check`."""
        base = self.commit(
            {
                "a.md": "Dispatch-R stops the train.\n",
                "limits.toml": "# The largest change to Dispatch-R.\nlimit = 400\n",
                "hooks.yaml": "files: ^crates/dispatchrr-\n",
            }
        )
        self.rename("app")
        for name, (old, new) in changes.items():
            file = next(self.folder.glob(f"{name}.*"))
            self.write(file.name, self.read(file.name).replace(old, new))
        return self.run_script("app", "--check", base, self.commit())

    def test_a_commit_that_only_renames_passes_the_check(self):
        done = self.check_after()
        self.assertEqual((done.returncode, done.stdout), (0, "The commit changes only the name.\n"), done.stderr)
        self.assertEqual(len(self.git("worktree", "list").splitlines()), 1)

    def test_one_other_changed_word_fails_the_check(self):
        done = self.check_after(a=("stops", "starts"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("+Rail Kitten starts the train.", done.stdout)

    def test_a_looser_limit_fails_the_check(self):
        done = self.check_after(limits=("400", "900"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("+limit = 900", done.stdout)

    def test_a_check_that_looks_for_the_wrong_name_fails_the_check(self):
        """The crates still have their old names, so the new pattern would find none of them."""
        done = self.check_after(hooks=("dispatchrr", "railkitten"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("+files: ^crates/railkitten-", done.stdout)

    def test_a_forgotten_name_fails_the_check(self):
        done = self.check_after(a=("Rail Kitten", "Dispatch-R"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("+Dispatch-R stops the train.", done.stdout)


if __name__ == "__main__":
    unittest.main()
