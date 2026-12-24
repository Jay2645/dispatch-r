#!/usr/bin/env python3
"""Checks the form of a commit message.

Write the summary like an instruction, such as "Add the roster", and leave off
the final period. Then leave a blank line and explain why you made the change.
To check a message, use this command from the repository root:

    python3 scripts/check-commit-form.py message.txt

Our commit hook checks only the messages of LLM agents. See
scripts/run-for-agents.sh for how the hook recognizes an agent. The hook adds the
argument --agent. With --agent, the script also refuses a message that does not
end with a line such as `Assisted-by: LLM`.

Other tools do a similar job. The tool named committed (version 1.1.12) catches
"added" but misses "Added". The tool named git-sumi has no rule for a missing
body. We could use gitlint to check for the period and the body, but we would
still have to write our own list of words to catch "Added".
"""

import argparse
import re
import subprocess
import sys
from pathlib import Path

VERBS = {
    "add", "change", "clean", "correct", "create", "fix", "implement", "keep", "make", "move",
    "refuse", "remove", "rename", "replace", "support", "update", "use",
}  # fmt: skip
WRONG_ENDINGS = ("s", "es", "d", "ed", "ing")
# Merge commits and fixup commits need only a summary. Git writes the message
# for a merge, and a fixup gets folded into an earlier commit.
# Git puts the name of a branch, tag, or commit in quotes. A summary that a person
# or an agent writes, such as "Merge the two lists", does not match.
NEEDS_ONLY_SUMMARY = re.compile(
    r"Merge ((remote-tracking )?branch(es)?|tags?|commits?) '|Merge pull request #|(fixup|squash)! "
)
BODY = re.compile(r"\n+(?!#|(?i:[\w-]+-by: ))[^\n]")
ASSISTED_BY = re.compile(r"^Assisted-by: *\S", re.IGNORECASE | re.MULTILINE)


def has_wrong_ending(word):
    stems = {word.removesuffix(ending) for ending in WRONG_ENDINGS if word.endswith(ending)}
    return any(stem in VERBS or f"{stem}e" in VERBS for stem in stems)


def trailers(message):
    """Returns the lines that git reads as trailers, such as "Co-Authored-By: Sam"."""
    command = ["git", "interpret-trailers", "--parse", "--no-divider"]
    return subprocess.run(command, input=message, stdout=subprocess.PIPE, encoding="utf-8", check=True).stdout


def problems(message, by_agent):
    summary, _, rest = message.lstrip("\n").partition("\n")
    first_word = re.match(r"[\w-]*", summary).group().lower()
    if has_wrong_ending(first_word):
        yield 'Start the summary with a word such as "Add" or "Fix", not "Added" or "Fixes".'

    if summary.endswith("."):
        yield "Remove the period at the end of the summary."

    if NEEDS_ONLY_SUMMARY.match(summary):
        return

    if not BODY.match(rest):
        yield "Leave a blank line below the summary, then write the reason for the change."

    if by_agent and not ASSISTED_BY.search(trailers(message)):
        yield (
            "If the message already ends with a line such as `Co-Authored-By: Sam`, write `Assisted-by: LLM` on the next "
            "line. Otherwise, leave a blank line after the message and then write `Assisted-by: LLM`."
        )


def main():
    parser = argparse.ArgumentParser(description="Checks the form of a commit message.")
    parser.add_argument("message", type=Path, help="the file with the commit message")
    parser.add_argument("--agent", action="store_true", help="also require an `Assisted-by:` line")
    arguments = parser.parse_args()
    found = list(problems(arguments.message.read_text(encoding="utf-8"), arguments.agent))
    for problem in found:
        print(problem)

    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
