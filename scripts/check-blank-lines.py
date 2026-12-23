#!/usr/bin/env python3
"""Checks that each multi-line block has a blank line before and after.

The script reads Rust (https://www.rust-lang.org/) files. The blocks are `if`,
`match`, `for`, `while`, and `loop` statements, and a `let` whose value is one
of those. Method calls on the end of a block are part of the block. A block that
opens or closes the block around it needs no blank line on that side. Comments
and attributes directly above a block belong to the block, so the blank line
goes above them.

The check reads the code with tree-sitter (https://tree-sitter.github.io/) and
its Rust grammar, which `.pre-commit-config.yaml` pins. The grammar does not
parse the code inside a macro call, so blocks there are not checked.

Similar tools: rustfmt can set a minimum number of blank lines, but only for the
whole file (`blank_lines_lower_bound`, nightly only). Clippy
(https://github.com/rust-lang/rust-clippy) has no lint for spacing between
statements. For JavaScript, padding-line-between-statements in ESLint
(https://eslint.org/) does this job.

To check every tracked Rust file, run from the repository root:

    pre-commit run check-blank-lines --all-files

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import sys
from pathlib import Path

import tree_sitter_rust
from tree_sitter import Language, Parser

BLOCKS = {"if_expression", "match_expression", "for_expression", "while_expression", "loop_expression"}
PARTS_OF_THE_NEXT_STATEMENT = {"line_comment", "block_comment", "attribute_item"}
# A method call, a field, `?`, or `.await` puts another node around a block.
# WRAPPERS lists each type of node with the field that holds the block. In a method
# call, for example, the field named `function` holds the block. None means that
# the block is the first child of the node.
WRAPPERS = {
    "call_expression": "function",
    "field_expression": "value",
    "try_expression": None,
    "await_expression": None,
}


def unwrapped(node):
    """Finds the expression that a statement starts with, or None."""
    if node.type == "expression_statement":
        node = node.child(0)
    if node.type == "let_declaration":
        node = node.child_by_field_name("value")
    while node and node.type in WRAPPERS:
        field = WRAPPERS[node.type]
        node = node.child_by_field_name(field) if field else node.child(0)
    return node


def is_multi_line_block(statement):
    block = unwrapped(statement)
    return bool(block) and block.type in BLOCKS and block.start_point.row != block.end_point.row


def with_lines_above(statement):
    """Finds the first of the comments and attributes directly above a statement."""
    first = statement
    while (above := first.prev_sibling).type in PARTS_OF_THE_NEXT_STATEMENT:
        follows_code = above.prev_sibling.end_point.row == above.start_point.row
        if follows_code or above.end_point.row < first.start_point.row - 1:
            break
        first = above
    return first


def statements_in(node):
    for child in node.children:
        if node.type == "block" and child.is_named:
            yield child
        yield from statements_in(child)


def findings_in(source):
    lines = source.splitlines()
    tree = Parser(Language(tree_sitter_rust.language())).parse(source)
    for statement in statements_in(tree.root_node):
        if not is_multi_line_block(statement):
            continue
        above = with_lines_above(statement).start_point.row - 1
        below = statement.end_point.row + 1
        around = statement.parent
        if above > around.start_point.row and lines[above].strip():
            yield statement.start_point.row + 1, "no blank line before this block"
        if below < around.end_point.row and lines[below].strip():
            yield below, "no blank line after this block"


def main(paths):
    findings = [f"{path}:{line}: {problem}" for path in paths for line, problem in findings_in(Path(path).read_bytes())]
    for finding in findings:
        print(finding)
    if findings:
        print("check-blank-lines: the rule is in CODE_QUALITY.md, under Write for people.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
