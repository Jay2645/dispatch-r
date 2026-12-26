#!/usr/bin/env python3
"""Finds structs and enums that have the same field or variant names.

If two types have the same fields, each new field has to be added to both types.
A person can easily forget one of the types. The script reads the Rust
(https://www.rust-lang.org/) code in `crates/`. It compares the field names of a
struct or the variant names of an enum with the names in the other types.
`RoadName` and `road_name` count as the same name.

If two types share at least four names, and those are at least 60% of the names
in the smaller type, the script reports the two types. It always compares types
in the same crate. If two crates are both Dispatch-R crates, or if one depends
on the other, the script also compares types across the two crates. The script
skips code that only tests use.

If two types are listed together in `scripts/separate-types.toml`, the script
does not report them. See the comment at the top of that file.

The script reads the code with tree-sitter (https://tree-sitter.github.io/) and
its Rust grammar. `.pre-commit-config.yaml` sets the version of both. Run the
check from the repository root:

    pre-commit run check-repeated-names --all-files

Lists every found problem. If anything is wrong, the script exits with status 1.

Similar tools: jscpd (https://jscpd.dev/) looks for runs of the same code. If two
types list the same fields in a different order, jscpd misses them.
cargo-scan-dupes (https://codeberg.org/DannyStoll/cargo-scan-dupes) compares
structs only with structs, and enums only with enums. ast-grep
(https://ast-grep.github.io/) looks at one file at a time. similarity-rs
(https://github.com/mizchi/similarity) has no list for types that have to be
separate.
"""

import sys
from collections import Counter, namedtuple
from itertools import combinations
from pathlib import Path

import tomli
import tree_sitter_rust
from tree_sitter import Language, Parser

SEPARATE_TYPES = Path("scripts/separate-types.toml")
# Types that have nothing to do with each other often share three names.
FEWEST_SHARED_NAMES = 4
SMALLEST_SHARE = 0.6
OUR_PREFIX = "dispatchrr-"
MEMBERS = {
    "struct_item": ("struct", "field_declaration"),
    "enum_item": ("enum", "enum_variant"),
}

RustType = namedtuple("RustType", "crate name keyword names place")


def is_test_code(node):
    """Looks for `#[cfg(test)]` in the lines above an item."""
    above = node.prev_named_sibling
    while above and above.type in {"attribute_item", "line_comment", "block_comment"}:
        if above.text == b"#[cfg(test)]":
            return True
        above = above.prev_named_sibling
    return False


def items_in(node):
    for child in node.named_children:
        if is_test_code(child):
            continue
        if child.type in MEMBERS:
            yield child
        yield from items_in(child)


def names_in(item, member_type):
    """Reads the names in one type. Each key is in lower case with no `_`, so `RoadName` matches `road_name`."""
    body = item.child_by_field_name("body")
    members = body.named_children if body else []
    names = [member.child_by_field_name("name").text.decode() for member in members if member.type == member_type]
    return {name.replace("_", "").lower(): name for name in names}


def types_in(path, crate):
    tree = Parser(Language(tree_sitter_rust.language())).parse(path.read_bytes())
    for item in items_in(tree.root_node):
        keyword, member_type = MEMBERS[item.type]
        name = f"{crate}::{item.child_by_field_name('name').text.decode()}"
        place = f"{path}:{item.start_point.row + 1}"
        yield RustType(crate, name, keyword, names_in(item, member_type), place)


def read_crates():
    """Reads the types in every crate and the dependencies of each crate."""
    types, dependencies = [], {}
    for manifest in sorted(Path("crates").glob("*/Cargo.toml")):
        settings = tomli.loads(manifest.read_text(encoding="utf-8"))
        crate = settings["package"]["name"]
        dependencies[crate] = set(settings.get("dependencies", {}))
        for path in sorted(manifest.parent.glob("src/**/*.rs")):
            if "tests" not in path.with_suffix("").parts:
                types.extend(types_in(path, crate))
    return types, dependencies


def are_related(one, other, dependencies):
    if one == other or other in dependencies[one] or one in dependencies[other]:
        return True
    return one.startswith(OUR_PREFIX) and other.startswith(OUR_PREFIX)


def repeats(types, dependencies):
    """Finds the pairs of types that share too many names."""
    for one, other in combinations(types, 2):
        shared = [name for key, name in one.names.items() if key in other.names]
        smaller = min(len(one.names), len(other.names))
        if len(shared) < FEWEST_SHARED_NAMES or len(shared) < SMALLEST_SHARE * smaller:
            continue
        if are_related(one.crate, other.crate, dependencies):
            yield one, other, shared


def list_problems(entry, found):
    """Finds what is wrong with one entry of the list of separate types."""
    if not entry.get("reason", "").strip():
        yield f"{SEPARATE_TYPES}: give a reason for the entry with {entry['types'][0]}."
    for one, other in combinations(entry["types"], 2):
        if (one, other) not in found and (other, one) not in found:
            yield (
                f"{SEPARATE_TYPES}: {one} and {other} do not share enough names to be in one entry."
                " Take one of the two out of the entry, or delete the whole entry."
            )


def is_listed(one, other, entries):
    """If both types have the same name, the entry has to hold that name twice."""
    return any(Counter([one.name, other.name]) <= Counter(entry["types"]) for entry in entries)


def main():
    entries = tomli.loads(SEPARATE_TYPES.read_text(encoding="utf-8")).get("separate", [])
    repeated, found = [], set()
    for one, other, shared in repeats(*read_crates()):
        found.add((one.name, other.name))
        if not is_listed(one, other, entries):
            repeated.append(
                f"{one.place}: the {one.keyword} {one.name} and the {other.keyword} {other.name} ({other.place})"
                f" share {len(shared)} names: {', '.join(shared)}"
            )
    wrong_entries = [problem for entry in entries for problem in list_problems(entry, found)]

    for problem in repeated + wrong_entries:
        print(problem)
    if repeated:
        print(
            "Write the shared fields in one type, and use that type in both places."
            " If the values have different types, try a generic type."
            f" If a shared type would cause a problem, add an entry to {SEPARATE_TYPES}."
            " Name that problem in the entry.",
            file=sys.stderr,
        )
    return 1 if repeated or wrong_entries else 0


if __name__ == "__main__":
    sys.exit(main())
