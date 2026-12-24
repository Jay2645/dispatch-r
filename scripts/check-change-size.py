#!/usr/bin/env python3
"""Fails when a change to the shipped program is over 400 lines.

A person has to be able to review a change in one sitting. The script counts
changed lines in Rust (https://www.rust-lang.org/), HTML, CSS, JavaScript, and
Cargo.toml files.

The script skips documents, translation files, tests, and developer scripts. If
.gitattributes marks a file as linguist-generated, the script skips that file
too.

    python3 scripts/check-change-size.py                  what is staged
    python3 scripts/check-change-size.py origin/main      a branch's pull request
    python3 scripts/check-change-size.py --cached TREE    what is staged on top of TREE

In a Rust file, the script finds the line where the test module starts. It skips
that line and everything below it. Clippy
(https://github.com/rust-lang/rust-clippy) warns if other code comes after the
tests.

GitHub (https://github.com/) has actions such as pr-size-labeler. Those actions
run only after a pull request is open. We also want to check the size before each
commit. rustloc (https://github.com/arthur-debert/rustloc) can tell test code
from the rest. If a test module has comments or blank lines, rustloc does not
count them as tests.

If the change is too big, the script exits with status 1. If git fails, the
script exits with status 2.
"""

import argparse
import re
import subprocess
import sys
from pathlib import PurePosixPath

LIMIT = 400
SHIPPED_SUFFIXES = (".rs", ".css", ".js", ".html")
TEST_FOLDERS = frozenset({"tests", "benches", "examples"})
# A test module starts at the left margin. There can be other attributes between
# #[cfg(test)] and the mod line.
TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]\n(?:#.*\n)*(?:pub(?:\(crate\))? )?mod \w+ \{", re.MULTILINE)
HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", re.MULTILINE)


class GitError(Exception):
    """Raised when a git command fails."""


def git(*arguments):
    done = subprocess.run(["git", *arguments], capture_output=True, check=False)
    if done.returncode:
        raise GitError(f"git {' '.join(arguments)}: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout.decode(errors="replace")


def changes(revisions):
    """Runs git diff and yields one (old path, new path, lines) entry for each file.

    The last value is the number of changed lines.
    """
    fields = git("diff", "--numstat", "-z", *revisions).split("\0")
    position = 0

    while position < len(fields) - 1:
        added, removed, path = fields[position].split("\t")
        old = path
        position += 1

        # For a renamed file, git prints an empty path first. Then git prints the old
        # path and the new path.
        if not path:
            old, path = fields[position], fields[position + 1]
            position += 2

        # git prints "-" for both counts of a binary file.
        yield old, path, 0 if added == "-" else int(added) + int(removed)


def is_shipped(path):
    """Returns true if the file at this path goes into the program."""
    if path == "Cargo.toml":
        return True
    if not path.startswith("crates/") or not TEST_FOLDERS.isdisjoint(PurePosixPath(path).parts):
        return False
    return path.endswith(SHIPPED_SUFFIXES) or path.endswith("/Cargo.toml")


def is_generated(path):
    return git("check-attr", "-z", "linguist-generated", "--", path).split("\0")[2] in ("set", "true")


def test_start(revision, path):
    """Returns the line number where the test module starts.

    If the file has no test module, returns infinity.
    """
    # A file that the change added has no old version to read. A file that the
    # change removed has no new version.
    listed = git("ls-files", "--", path) if not revision else git("ls-tree", "--name-only", revision, "--", path)
    if not listed:
        return float("inf")

    text = git("show", f"{revision}:{path}")
    found = TEST_MODULE.search(text)
    return text.count("\n", 0, found.start()) + 1 if found else float("inf")


def test_lines(revisions, old_revision, new_revision, old, new):
    """Counts the changed lines inside a Rust file's test module."""
    before, after = test_start(old_revision, old), test_start(new_revision, new)
    total = 0

    for hunk in HUNK.finditer(git("diff", "-U0", *revisions, "--", old, new)):
        for start, count, limit in ((hunk[1], hunk[2], before), (hunk[3], hunk[4], after)):
            first = int(start)
            end = first + (1 if count is None else int(count))
            total += max(0, end - max(first, limit))

    return total


def check(args):
    """Returns the number of changed lines that count."""
    if args.base:
        old_revision = git("merge-base", args.base, "HEAD").strip()
        new_revision, revisions = "HEAD", [old_revision, "HEAD"]
    else:
        # "git show :path" prints the staged copy of a file. To get that copy, pass an
        # empty string as the revision.
        old_revision, new_revision = args.cached or "HEAD", ""
        revisions = ["--cached", old_revision]

    total = 0

    for old, new, lines in changes(revisions):
        if not is_shipped(new) or is_generated(new):
            continue

        if new.endswith(".rs"):
            lines -= test_lines(revisions, old_revision, new_revision, old, new)

        total += lines

    return total


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base", nargs="?", help="measure everything since this commit")
    parser.add_argument("--cached", metavar="TREE", help="measure what is staged on top of TREE")
    args = parser.parse_args()

    try:
        total = check(args)
    except GitError as error:
        print(f"check-change-size: {error}", file=sys.stderr)
        return 2

    if total <= LIMIT:
        return 0

    print(f"check-change-size: this change edits {total} lines of the program. The limit is {LIMIT}.", file=sys.stderr)
    print(
        "check-change-size: split it into changes that each stand on their own "
        '(CONTRIBUTING.md, "Steps for every change").',
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
