#!/usr/bin/env python3
"""Checks the form of a commit message.

Write the summary like an instruction, such as "Add the roster", and leave off
the final period. Then leave a blank line and explain why you made the change.
To check a message, use this command from the repository root:

    python3 scripts/check-commit-form.py message.txt

Our commit hook runs this script with --agents-only. With that option, the
script only checks messages from LLM agents. To tell whether an agent is
committing, the script looks for CLAUDE_CODE_CHILD_SESSION=1. Claude Code
(https://claude.com/product/claude-code) sets that variable for every command
it runs.

Other tools do a similar job. The tool named committed (version 1.1.12) catches
"added" but misses "Added". The tool named git-sumi has no rule for a missing
body. We could use gitlint to check for the period and the body, but we would
still have to write our own list of words to catch "Added".
"""

import argparse
import os
import re
import sys
from pathlib import Path

VERBS = {
    "add", "change", "clean", "correct", "create", "fix", "implement", "keep", "make", "move",
    "refuse", "remove", "rename", "replace", "support", "update", "use",
}  # fmt: skip
WRONG_ENDINGS = ("s", "es", "d", "ed", "ing")
# Merge commits and fixup commits can go without a body. Git writes the message
# for a merge, and a fixup gets folded into an earlier commit.
NEEDS_NO_BODY = re.compile(r"Merge (branch|remote-tracking|tag|commit|pull request)|(fixup|squash)! ")
BODY = re.compile(r"\n+(?!#|(?i:[\w-]+-by: ))[^\n]")


def has_wrong_ending(word):
    stems = {word.removesuffix(ending) for ending in WRONG_ENDINGS if word.endswith(ending)}
    return any(stem in VERBS or f"{stem}e" in VERBS for stem in stems)


def problems(message):
    summary, _, rest = message.lstrip("\n").partition("\n")
    first_word = re.match(r"[\w-]*", summary).group().lower()
    if has_wrong_ending(first_word):
        yield 'Start the summary with a word such as "Add" or "Fix", not "Added" or "Fixes".'

    if summary.endswith("."):
        yield "Remove the period at the end of the summary."

    if not NEEDS_NO_BODY.match(summary) and not BODY.match(rest):
        yield "Leave a blank line below the summary, then write the reason for the change."


def main():
    parser = argparse.ArgumentParser(description="Checks the form of a commit message.")
    parser.add_argument("--agents-only", action="store_true", help="skip messages that people write")
    parser.add_argument("message", type=Path, help="the file with the commit message")
    arguments = parser.parse_args()
    if arguments.agents_only and os.environ.get("CLAUDE_CODE_CHILD_SESSION") != "1":
        return 0

    found = list(problems(arguments.message.read_text(encoding="utf-8")))
    for problem in found:
        print(problem)

    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
