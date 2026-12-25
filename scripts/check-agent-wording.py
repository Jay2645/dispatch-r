#!/usr/bin/env python3
"""Checks the lines that an LLM agent wrote against the wording rules for agents.

Vale (https://vale.sh/) checks some wording rules only for agents. .vale.ini
sets each of those rules to warning, and Vale shows only errors by default. They
include most of our own rules about how a sentence is built. They also include
rules from the ai-tells and AvoidAIWriting packages, which find the writing
habits of LLMs. This script asks Vale for those warnings. The commit hooks run
the script only in an LLM agent's clone. To run it yourself, install Vale and
use this command from the repository root:

    python3 scripts/check-agent-wording.py FILE...

If git tracks a file, the script checks only the lines that an agent wrote. git
blame gives the commit of each line. In an agent's clone, the lines that are not
committed yet are the agent's. If pre-commit is checking a range of commits, the
agent's lines come from the commits in the range that have an `Assisted-by:`
line. reviewdog (https://github.com/reviewdog/reviewdog) was compared for this
job. reviewdog picks lines from a diff, and this script has to pick them by the
commit that wrote them.

If git does not track a file, the script checks every line. With --path, the
script reads text from standard input and checks every line of the text.
"""

import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

LISTED = re.compile(r"^([\w-]+\.\w+) *= *warning\s*$", re.MULTILINE)
# The first line about each line in the output of `git blame --porcelain`: the
# hash of the commit, the old line number, and the new line number.
BLAMED = re.compile(r"^([0-9a-f]{40}) \d+ (\d+)", re.MULTILINE)
# git blame gives this hash to a line that is not committed yet.
NOT_COMMITTED = "0" * 40


def vale(arguments, text=None):
    """Runs Vale with the rules that .vale.ini sets to warning. Returns what Vale finds in each file."""
    rules = LISTED.findall(Path(".vale.ini").read_text(encoding="utf-8"))
    if not rules:
        sys.exit("check-agent-wording: .vale.ini sets no rule to warning")

    only_those = " or ".join(f'.Name == "{rule}"' for rule in rules)
    command = ["vale", "--output=JSON", "--minAlertLevel=warning", f"--filter={only_those}", *arguments]
    result = subprocess.run(command, input=text, capture_output=True, encoding="utf-8", check=False)
    if result.returncode not in (0, 1):
        sys.exit(result.stderr or result.stdout)

    return json.loads(result.stdout)


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, encoding="utf-8", check=True).stdout


def agent_commits(start, end):
    """Returns the hashes of the commits in a range whose message has an `Assisted-by:` line."""
    trailer = "%(trailers:key=Assisted-by,valueonly,separator=%x20)"
    log = git("log", f"--format=%H {trailer}", f"{start}..{end}")
    return {words[0] for line in log.splitlines() if len(words := line.split()) > 1}


def agent_lines(name):
    """Returns the numbers of the lines that an agent wrote. Returns None for a file that git does not track."""
    tracked = subprocess.run(["git", "ls-files", "--error-unmatch", "--", name], capture_output=True, check=False)
    if tracked.returncode:
        return None

    # pre-commit (https://pre-commit.com/) sets these two variables when it
    # checks the changes between two commits.
    start, end = os.environ.get("PRE_COMMIT_FROM_REF"), os.environ.get("PRE_COMMIT_TO_REF")
    wanted = {NOT_COMMITTED}
    revision = []
    if start and end:
        wanted = agent_commits(start, end)
        revision = [end]

    blame = git("blame", "--porcelain", *revision, "--", name)
    return {int(line) for commit, line in BLAMED.findall(blame) if commit in wanted}


def main():
    parser = argparse.ArgumentParser(description="Checks an agent's lines against the wording rules for agents.")
    checked = parser.add_mutually_exclusive_group()
    checked.add_argument("files", nargs="*", default=[], help="the files to check")
    checked.add_argument("--path", help="read standard input as a file with this name")
    arguments = parser.parse_args()
    if not arguments.files and not arguments.path:
        return 0

    if arguments.path:
        reports = vale([f"--path={arguments.path}"], sys.stdin.read())
    else:
        reports = vale(arguments.files)

    status = 0
    for name, found in reports.items():
        lines = None if arguments.path else agent_lines(name)
        for report in found:
            if lines is not None and report["Line"] not in lines:
                continue

            print(f"{name}:{report['Line']}:{report['Check']}:{report['Message']}")
            status = 1

    return status


if __name__ == "__main__":
    sys.exit(main())
