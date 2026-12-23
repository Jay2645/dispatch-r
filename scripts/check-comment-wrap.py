#!/usr/bin/env python3
"""Checks that code comments are wrapped at column 80.

The script reads Rust (https://www.rust-lang.org/) files. Each `//`, `///`, and
`//!` comment line ends by column 80, counting its indentation, as rustfmt's
`comment_width` counts it. A line broken early is wrong too: the next line's
first word must not fit on it. A blank comment line, a list item, or a heading
starts a new paragraph, and the indented lines below a list item belong to it.
Headings, code blocks, table rows, link definitions, quotes, other indented
lines, and a line holding one long word are kept as written.

Similar tools: rustfmt wraps long comments only on nightly Rust. Rustfmt never
joins a line broken early. cargo-spellcheck can reflow doc comments, but not
plain `//` comments, and it is a large program to install for this one rule. Run
this script from the repository root, with no arguments for every tracked Rust
file, or with the files to read:

    python3 scripts/check-comment-wrap.py [file ...]

Lists every found problem. If anything is wrong, the script exits with status
1.

An editor's rewrap command with the width set to 80 fixes the wrapping (`:set
textwidth=80` then `gq` in Vim, or Rewrap in VS Code).
"""

import re
import subprocess
import sys
from pathlib import Path

COMMENT_WIDTH = 80
COMMENT = re.compile(r"^(\s*)(//[/!]?)(.*)$")
LIST_ITEM = re.compile(r"^\s*(?:[-*]|\d+\.)\s+")
HEADING = re.compile(r"^\s*#+\s")
KEPT_AS_WRITTEN = re.compile(r"^(?:\s{2,}\S|\s*>|\s*\||\s*\[[^\]]+\]:\s)")
FENCE = re.compile(r"^\s*```")


def tracked_rust_files():
    output = subprocess.run(["git", "ls-files", "*.rs"], capture_output=True, text=True, check=True).stdout
    return output.splitlines()


def comment_lines(source):
    """Yields (line number, indentation, comment marker, text after it) for each comment line."""
    for number, line in enumerate(source.splitlines(), start=1):
        match = COMMENT.match(line)
        if match:
            yield number, match.group(1), match.group(2), match.group(3)


def comment_paragraphs(source):
    """Yields each comment paragraph as a list of (line number, line without its end)."""
    paragraph, previous, in_fence, list_column = [], None, False, None
    for number, indent, marker, text in comment_lines(source):
        if previous != (number - 1, indent, marker):
            in_fence, list_column = False, None
            yield from flush(paragraph)
        previous = (number, indent, marker)
        if FENCE.match(text):
            in_fence = not in_fence
        list_item = LIST_ITEM.match(text)
        if list_item:
            list_column = len(list_item.group())
        continues_item = list_column is not None and re.match(rf" {{{list_column}}}\S", text)
        if in_fence or FENCE.match(text) or not text.strip() or HEADING.match(text):
            yield from flush(paragraph)
            continue
        if KEPT_AS_WRITTEN.match(text) and not continues_item:
            list_column = None
            yield from flush(paragraph)
            continue
        if list_item:
            yield from flush(paragraph)
        paragraph.append((number, indent + marker + text.rstrip()))
    yield from flush(paragraph)


def flush(paragraph):
    """Yields a copy of the paragraph if it has lines, and empties it."""
    if paragraph:
        yield list(paragraph)
    paragraph.clear()


def words_after_marker(line):
    return COMMENT.match(line).group(3).split()


def wrap_findings(source):
    for paragraph in comment_paragraphs(source):
        following = [words_after_marker(line)[0] for _, line in paragraph[1:]] + [None]
        for (number, line), next_word in zip(paragraph, following):
            if len(line) > COMMENT_WIDTH and len(words_after_marker(line)) > 1:
                yield number, f"comment line runs past column {COMMENT_WIDTH}"
            elif next_word and len(line) + 1 + len(next_word) <= COMMENT_WIDTH:
                yield number, f'comment line broken early; "{next_word}" fits on it'


def main(paths):
    findings = []
    for path in paths or tracked_rust_files():
        if not path.endswith(".rs") or not Path(path).is_file():
            continue
        source = Path(path).read_text(encoding="utf-8")
        findings += [f"{path}:{number}: {reason}" for number, reason in wrap_findings(source)]
    for finding in findings:
        print(finding)
    if findings:
        print("check-comment-wrap: the rule is in CODE_QUALITY.md, under Comments.", file=sys.stderr)
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
