#!/usr/bin/env python3
"""Shows a reviewer where a change may have made a test weaker.

The script lists every test assertion that the change removed or rewrote. If the
change only moves an assertion or changes its layout, the script leaves that
assertion out of the list. If the change edits only test files, the script
prints nothing.

The script reads every changed Rust (https://www.rust-lang.org/), Python
(https://www.python.org/), JavaScript, and shell file. Rust unit tests sit in
the same file as the code, so reading only the test files would miss them. The
script finds assertions with ast-grep (https://ast-grep.github.io/), which reads
code the way a compiler does.

The script writes the list in Markdown. GitHub (https://github.com/) can then
show the list on the summary page of a pull request's checks. The list is only a
note for the reviewer. Usage:

    pip install -r tools/requirements-dev.txt
    python3 scripts/changed-assertions.py origin/main

Similar tools: On every pull request, cargo-mutants (https://mutants.rs/) makes
small edits to the code and checks that a test fails. cargo-mutants takes
minutes to run. Its report lists the edits that no test caught. It does not list
the assertions that a pull request removed. difftastic
(https://difftastic.wilfred.me.uk/) compares the structure of code, but it shows
every change and cannot list only the assertions.
"""

import argparse
import re
import subprocess
import sys
from collections import Counter

from ast_grep_py import SgRoot

LANGUAGES = {"rs": "rust", "py": "python", "js": "javascript", "mjs": "javascript", "sh": "bash"}
TEST_FILE = re.compile(r"(^|/)tests?/|_tests?\.|\.test\.|\.spec\.|(^|/)test_[^/]*\.py$")

# ast-grep gives each piece of code a type, such as "call" for a function call.
# An assertion can have any of the types in the table below. The pattern next to
# a type shows how an assertion of that type starts. For example, a function
# call is an assertion if the name of the function starts with `assert`. The
# table also has `fail` and `expect`, the two functions that our shell tests use
# to check a result.
CALL = re.compile(r"([\w.:]*[.:])?(debug_)?assert(?![a-z])|expect\(")
ASSERTIONS = {
    "macro_invocation": CALL,
    "call_expression": CALL,
    "call": CALL,
    "assert_statement": CALL,
    "attribute_item": re.compile(r"#\[([\w:]*\btest|should_panic)\b"),
    "command": re.compile(r"(fail|expect)\s"),
}
SHELL_CHECK = {"command", "list", "case_item", "case_statement"}


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout


def assertions(node):
    """Yields each assertion in the code."""
    pattern = ASSERTIONS.get(node.kind())
    if pattern is None or not pattern.match(node.text()):
        for child in node.children():
            yield from assertions(child)

        return

    # Our shell tests write the condition first and then call `fail`, as in
    # `[ -f out ] || fail "no output"`.
    while node.kind() in SHELL_CHECK and node.parent().kind() in SHELL_CHECK:
        node = node.parent()

    yield node


def words(node):
    """Returns the words and symbols of an assertion.

    Leaves out comments and everything that a formatter can add.
    """
    if "comment" in node.kind():
        return []

    children = node.children()
    # ast-grep can lose part of a Python string when it splits the string into
    # pieces. For `"saved\n"`, ast-grep gives the quotes and the `\n` but loses
    # the word "saved". If any text is lost, the script compares the whole
    # string.
    text_in_children = "".join(child.text() for child in children)
    if "".join(node.text().split()) != "".join(text_in_children.split()):
        return [node.text()]

    # If the message of a Python assertion is too long for its line, Ruff
    # (https://docs.astral.sh/ruff/) wraps the message in parentheses.
    if node.kind() == "parenthesized_expression" and node.parent().kind() == "assert_statement":
        children = children[1:-1]

    found = [word for child in children for word in words(child)]
    # A formatter adds a comma after the last item of a list that it splits over
    # several lines. That comma changes nothing. The comma in `(1,)` has to stay,
    # because Python reads `(1,)` as a tuple and `(1)` as a number.
    is_one_item_tuple = node.kind() == "tuple" and [child.kind() for child in children].count(",") == 1
    ends_with_bracket = bool(children) and children[-1].text() in {")", "]", "}"}
    if ends_with_bracket and not is_one_item_tuple and found[-2:-1] == [","]:
        del found[-2]

    return found


def count_assertions(commit, file):
    """Counts how many times each assertion appears in one version of a file.

    Also returns the text of each assertion.
    """
    if not git("ls-tree", "--full-tree", commit, "--", file):
        return Counter(), {}

    root = SgRoot(git("show", f"{commit}:{file}"), LANGUAGES[file.rsplit(".", 1)[1]]).root()
    texts = [(tuple(words(node)), " ".join(node.text().split())) for node in assertions(root)]
    return Counter(key for key, _ in texts), dict(texts)


def removed_assertions(before, files):
    """Finds the assertions that the change removed.

    Skips every assertion that only moved. Yields the text of each removed
    assertion and the name of the file that used to contain the assertion.
    """
    lost, gained, texts = {}, Counter(), {}
    for file in files:
        old, old_texts = count_assertions(before, file)
        new, _ = count_assertions("HEAD", file)
        lost[file] = old - new
        gained += new - old
        texts |= old_texts

    for file, missing in lost.items():
        moved = missing & gained
        gained -= moved
        for key in (missing - moved).elements():
            yield texts[key], file


def main():
    parser = argparse.ArgumentParser(description="Lists the test assertions that a change removed.")
    parser.add_argument("base", help="the branch or commit to compare with HEAD")
    base = parser.parse_args().base
    try:
        before = git("merge-base", base, "HEAD").strip()
    except subprocess.CalledProcessError as error:
        sys.exit(
            f"changed-assertions: cannot compare HEAD with {base}. To download the missing commits, run `git fetch`. In a shallow clone, run `git fetch --unshallow`. {error.stderr}"
        )

    patterns = [f":/*.{ending}" for ending in LANGUAGES]
    files = git("diff", "-z", "--no-renames", "--name-only", before, "HEAD", "--", *patterns).split("\0")[:-1]
    if all(TEST_FILE.search(file) for file in files):
        return

    notes = [f"- `{file}`: `{text}`" for text, file in removed_assertions(before, files)]
    if notes:
        print("### Test assertions changed or removed\n")
        print("For each assertion below, check that a test still covers the same behavior:\n")
        print("\n".join(notes))


if __name__ == "__main__":
    main()
