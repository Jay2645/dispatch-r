#!/usr/bin/env python3
"""Checks that no crate's `rust-version` is higher than the crate needs.

The `oldest-rust` job fails if a `rust-version` is too low. This script finds
each `rust-version` that is too high.

cargo-msrv (https://github.com/foresterre/cargo-msrv) does the search for the
lowest version of Rust (https://www.rust-lang.org/) that builds a crate. Cargo
refuses to build a crate with a Rust that is older than the `rust-version` of the
crate, or of a crate that it depends on. For that reason, the script copies the
workspace and lowers every `rust-version` in the copy before the search. The
numbers of published crates stay as they are.

Run this script from the repository root:

    python3 scripts/check-rust-versions-needed.py [--dry-run]

The script lists every `rust-version` that is too high. For each one, it also
gives the lowest version that works. If any `rust-version` is too high, the
script exits with status 1. If a command fails, or if the search finds no
version that builds a crate, the script exits with status 2.

cargo-msrv installs old versions of Rust with rustup (https://rustup.rs/).
With `--dry-run`, the script lists the searches that it would do, and installs
nothing.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# Rust 1.85 was the first Rust with the 2024 edition. No crate here can use a
# Rust older than 1.85.
OLDEST_MINOR = 85
LINUX = "x86_64-unknown-linux-gnu"
WINDOWS = "x86_64-pc-windows-msvc"
BROWSER = "wasm32-unknown-unknown"
# This crate is the program that a browser runs. The script also checks this
# crate, and the crates that it depends on, for the browser.
WEB_PAGE = "dispatchrr-web"
# These settings turn a warning into an error. A warning from an older Rust does
# not show that a `rust-version` is right, so the search runs without them.
FLAGS = ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS")


class CheckError(Exception):
    """The script raises this error if it cannot tell whether a number is too high.

    The number is a crate's `rust-version`.
    """


def run(command, folder):
    environment = {key: value for key, value in os.environ.items() if key not in FLAGS}
    done = subprocess.run(command, cwd=folder, env=environment, capture_output=True, text=True, check=False)

    if done.returncode:
        raise CheckError(f"{' '.join(command)}\n{done.stderr}{done.stdout}")

    return done.stdout


def members(folder):
    """Returns what `cargo metadata` prints about the workspace and its crates."""
    printed = run(["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], folder)
    return json.loads(printed)


def by_name(metadata):
    return sorted(metadata["packages"], key=lambda package: package["name"])


def minor(version):
    return int(version.split(".")[1])


def web_page_crates(folder, names):
    if WEB_PAGE not in names:
        return set()

    command = ["cargo", "tree", "--locked", "-p", WEB_PAGE, "--target", BROWSER, "-e", "normal,build"]
    printed = run([*command, "--prefix", "none"], folder)
    return {line.split()[0] for line in printed.splitlines() if line} & names


def lowest_for_target(folder, package, target):
    """Returns the second number of the oldest Rust that builds the crate."""
    check = ["cargo", "check", "--locked", "--target", target]
    # The script does not build the tests for the browser, because a browser
    # runs only the program.
    check += [] if target == BROWSER else ["--all-targets"]
    search = ["cargo", "msrv", "--output-format", "minimal", "find", "--target", target]
    search += ["--manifest-path", package["manifest_path"]]
    search += ["--min", f"1.{OLDEST_MINOR}", "--max", package["declared"]]
    answer = run([*search, "--", *check], folder).split()

    # cargo-msrv prints "none" if no version in the range builds the crate.
    if not answer or answer[-1] == "none":
        raise CheckError(f"{package['name']} does not build with Rust {package['declared']} for {target}")

    return minor(answer[-1])


def lowest_needed(folder, package, targets):
    """Returns the second number of the oldest Rust that builds every target."""
    needed = OLDEST_MINOR

    for target in targets:
        needed = max(needed, lowest_for_target(folder, package, target))

        if needed >= minor(package["declared"]):
            break

    return needed


def with_dependencies(name, needed, packages):
    """Returns the oldest Rust for a crate and the crates that it depends on.

    Cargo refuses a crate that gives a lower number than a crate it depends on.
    """
    waiting, seen = [name], set()

    while waiting:
        current = waiting.pop()

        if current in seen:
            continue

        seen.add(current)
        waiting += [dependency["name"] for dependency in packages[current]["dependencies"] if "path" in dependency]

    return max(needed[current] for current in seen)


def lower_every_number(packages):
    """Writes the oldest possible `rust-version` into each crate of the copy."""
    for package in packages:
        manifest = Path(package["manifest_path"])
        text = manifest.read_text(encoding="utf-8")
        lowered = re.sub(r"(?m)^rust-version *=.*$", f'rust-version = "1.{OLDEST_MINOR}"', text)
        manifest.write_text(lowered, encoding="utf-8")


def too_high(folder):
    """Returns one line for each crate with a `rust-version` that is too high."""
    metadata = members(folder)
    packages = by_name(metadata)

    for package in packages:
        package["declared"] = package["rust_version"]

    lower_every_number(packages)
    # With everything downloaded first, a lost network connection cannot look
    # like a Rust that is too old.
    run(["cargo", "fetch", "--locked"], folder)
    in_browser = web_page_crates(folder, {package["name"] for package in packages})
    needed = {}

    for package in packages:
        targets = [LINUX, WINDOWS] + ([BROWSER] if package["name"] in in_browser else [])
        # A crate that declares the oldest Rust has nothing to search for.
        searched = minor(package["declared"]) > OLDEST_MINOR
        needed[package["name"]] = lowest_needed(folder, package, targets) if searched else OLDEST_MINOR

    named = {package["name"]: package for package in packages}
    found = []

    for package in packages:
        lowest = with_dependencies(package["name"], needed, named)

        if lowest >= minor(package["declared"]):
            continue

        manifest = Path(package["manifest_path"]).relative_to(Path(metadata["workspace_root"]))
        found.append(
            f'{manifest.as_posix()}: `rust-version` is "{package["declared"]}". '
            f'The crate builds with Rust 1.{lowest}. Set `rust-version` to "1.{lowest}".'
        )

    return found


def plan(root):
    """Returns one line for each crate that the script would search."""
    return [
        f"{package['name']}: would search from 1.{OLDEST_MINOR} to {package['rust_version']}"
        for package in by_name(members(root))
        if minor(package["rust_version"]) > OLDEST_MINOR
    ]


def main():
    parser = argparse.ArgumentParser(description="Finds a `rust-version` that is higher than the crate needs.")
    parser.add_argument("--dry-run", action="store_true", help="only list the searches that the script would do")
    root = Path.cwd()

    dry_run = parser.parse_args().dry_run

    try:
        if dry_run:
            print("\n".join(plan(root)))
            return 0

        found = search_a_copy(root)
    except CheckError as error:
        print(f"check-rust-versions-needed: the script cannot tell: {error}", file=sys.stderr)
        return 2

    for line in found:
        print(line)

    return 1 if found else 0


def search_a_copy(root):
    """Returns the lines that `too_high` gives for a copy of the workspace."""
    # The script lowers each `rust-version` in a copy of the workspace. Your
    # files stay as they are.
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary).resolve() / "workspace"
        ignored = shutil.ignore_patterns(".git", "target", "node_modules")
        shutil.copytree(root, folder, symlinks=True, ignore=ignored)
        return too_high(folder)


if __name__ == "__main__":
    sys.exit(main())
