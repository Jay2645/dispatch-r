#!/usr/bin/env python3
"""Lists the changed files that ship with Dispatch-R or that may decide how it works.

    python3 scripts/find-shipping-files.py BASE NEW

BASE and NEW are commits, or hashes that `git write-tree` printed. If an LLM agent made
the change, the list decides how many rounds of review the change needs (requirement
PROJ-6 in docs/REQUIREMENTS.md). If the script prints a file, the change needs three
rounds. If the script prints nothing, one round is enough.
scripts/write-review-brief.py asks this script before it writes a brief.
scripts/run-checks.sh asks it too. After a check fails on GitHub
(https://github.com/), the option --repair skips checks only if this script prints
nothing.

The script lists a changed file in each of these cases:

- No pattern in the table `PROCESS_FILES` matches the file. If you add a new type of
  tool, add a pattern for its files to that table.
- The file is in the table `SHIPPING_FILES`.
- The file is protected (docs/process/protected-files.txt).

The labeler action (https://github.com/actions/labeler) can also sort files by their
paths, but it works only on a pull request. We review a change before the commit, so
the action cannot help here. scripts/pick-checks.py has tables of files too, but they
name the checks that read each file. A check can read both a tool and the program.
"""

import argparse
import subprocess
import sys
from fnmatch import fnmatchcase

PROTECTED_LIST = "docs/process/protected-files.txt"
# These files are only for working on the project. A `*` also matches
# a slash, so `scripts/*` includes the files in scripts/tests/.
PROCESS_FILES = (
    "scripts/*",
    "tools/*",
    "agent-workflow/*",
    "docs/process/*.md",
    "AGENTS.md",
    "CLAUDE.md",
    ".agents/*",
    ".aislop/*",
    ".ast-grep/*",
    ".claude/*",
    ".github/*",
    ".vale/*",
    ".vscode/*",
    ".editorconfig",
    ".jscpd.json",
    ".markdownlint-cli2.yaml",
    ".pre-commit-config.yaml",
    ".vale.ini",
    "_typos.toml",
    "lychee.toml",
    "ruff.toml",
    "rustfmt.toml",
)
# The patterns above match these files too, but a mistake in one of them can reach the
# people who use Dispatch-R.
SHIPPING_FILES = (
    # The Dockerfile runs these two scripts when it builds the server.
    "scripts/fetch-tool.sh",
    "scripts/install-dx.sh",
    # Every screen has to follow this checklist.
    "docs/process/accessibility-checklist.md",
)


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, encoding="utf-8", check=True).stdout


def shipping_files(base, new):
    """Returns the changed files that need three rounds of review. A protected file always needs them."""
    always = {*SHIPPING_FILES, *git("show", f"{base}:{PROTECTED_LIST}").splitlines()}
    # With --no-renames, git lists the old name and the new name of a moved file.
    changed = git("diff", "--no-renames", "--name-only", "-z", base, new).split("\0")[:-1]
    return [
        file for file in changed if file in always or not any(fnmatchcase(file, pattern) for pattern in PROCESS_FILES)
    ]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base", help="the commit or tree that the change starts from")
    parser.add_argument("new", help="the commit or tree that has the change")
    args = parser.parse_args()
    try:
        files = shipping_files(args.base, args.new)
    except subprocess.CalledProcessError as error:
        sys.exit(error.stderr.strip())

    for file in files:
        print(file)


if __name__ == "__main__":
    main()
