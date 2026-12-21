#!/usr/bin/env python3
"""Checks that each multi-line block in Rust has a blank line before and after.

The blocks are `if`, `match`, `for`, `while`, and `loop` statements, and a `let`
whose value is one of those. A block that opens or closes the block around it
needs no blank line on that side. A block that ends with a comma, such as an
item in a list or a match arm, needs no blank line after it. Comments and
attributes directly above a block belong to the block, so the blank line goes
above them.

The check reads rustfmt's layout line by line. A block starts on a line that
begins with one of those words. Its body opens with `{` at the end of that
line or, when rustfmt breaks a long condition over several lines, with `{` on
a line of its own at the same indent. The block ends at the first line at that
indent that starts with `}` and does not go on with `else`.

Why our own: rustfmt sets blank lines only by a count for the whole file
(`blank_lines_lower_bound`, nightly only), and clippy has no lint for spacing
between statements. ESLint's padding-line-between-statements does this job for
JavaScript only.

Run from the repository root, with no arguments for every tracked Rust file or
with the files to read:

    python3 scripts/check-blank-lines.py [file ...]

Prints each finding and exits with status 1 if there is one.
"""

import re
import subprocess
import sys
from pathlib import Path

BLOCK_START = re.compile(r"^(\s*)(?:let\b[^=]*=\s*)?(?:if|match|for(?!<)|while|loop)\b")
ELSE = re.compile(r"^\s*\}\s*else\b")
COMMENT = re.compile(r"^\s*//")
ATTRIBUTE = re.compile(r"^\s*#\[")


def tracked_rust_files():
    output = subprocess.run(["git", "ls-files", "*.rs"], capture_output=True, text=True, check=True).stdout
    return output.splitlines()


def indent_of(line):
    return len(line) - len(line.lstrip())


def body_start(lines, start, indent):
    """Finds the line whose `{` opens the block's body, or None for one line."""
    if lines[start].rstrip().endswith("{"):
        return start
    for index in range(start + 1, len(lines)):
        line = lines[index]
        if indent_of(line) > indent:
            continue
        return index if line.strip() == "{" else None
    return None


def block_end(lines, start, indent):
    for index in range(start + 1, len(lines)):
        line = lines[index]
        if indent_of(line) != indent or not line.lstrip().startswith("}"):
            continue
        if ELSE.match(line):
            continue
        return index
    return None


def opens_block(line):
    return line.rstrip().endswith(("{", "(", "[", "=>", "="))


def closes_block(line):
    return line.lstrip().startswith("}")


def line_above(lines, start):
    index = start - 1
    while index >= 0 and (COMMENT.match(lines[index]) or ATTRIBUTE.match(lines[index])):
        index -= 1
    return lines[index] if index >= 0 else ""


def findings_in(path):
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    for start, line in enumerate(lines):
        match = BLOCK_START.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        body = body_start(lines, start, indent)
        if body is None:
            continue
        end = block_end(lines, body, indent)
        if end is None:
            continue
        above = line_above(lines, start)
        if above.strip() and not opens_block(above):
            yield f"{path}:{start + 1}: no blank line before this block"
        if lines[end].rstrip().endswith(","):
            continue
        below = lines[end + 1] if end + 1 < len(lines) else ""
        if below.strip() and not closes_block(below):
            yield f"{path}:{end + 1}: no blank line after this block"


def main(argv):
    paths = argv or tracked_rust_files()
    findings = [finding for path in paths if path.endswith(".rs") for finding in findings_in(path)]
    for finding in findings:
        print(finding)
    if findings:
        print("check-blank-lines: the rule is in CODE_QUALITY.md, under Write for people.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
