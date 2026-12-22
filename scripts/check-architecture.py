#!/usr/bin/env python3
"""Checks that no stand-alone crate depends on a Dispatch-R crate.

A stand-alone crate is one without the `dispatchrr-` prefix: a protocol or file format that
anyone can reuse, so it must have nothing in it about Dispatch-R (CONTRIBUTING.md, "Crates").
Run it from the repository root (it needs cargo):

    python3 scripts/check-architecture.py

It prints every dependency that breaks the rule and exits with status 1 if there is one. If
cargo is missing or fails, it prints cargo's error and exits with status 2.

Similar tools: cargo-deny's [bans] can refuse a crate except to the wrappers listed beside it, but
each Dispatch-R crate would need its own entry naming every other one, kept by hand, and a new crate
left off the list would slip through, which is the very mistake this guards against. cargo-guppy is
a library for querying the dependency graph, so using it means writing a Rust program that does what
these few lines do; cargo-hakari builds workspace-hack crates, and cargo-modules draws the modules
inside one crate; neither checks a rule between crates. This reads `cargo metadata` and applies the
rule by name, so a new crate is covered the moment it exists.
"""

import json
import subprocess
import sys

PREFIX = "dispatchrr-"


class CargoFailed(Exception):
    """cargo could not be run, or could not read the workspace."""


def workspace_dependencies():
    """Crate name -> names of the crates it depends on, for the workspace's crates."""
    try:
        result = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"],
            check=False,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError as error:
        raise CargoFailed("cargo is not installed, or not on the PATH") from error
    if result.returncode != 0:
        raise CargoFailed(result.stderr.strip() or f"cargo metadata exited with status {result.returncode}")
    packages = json.loads(result.stdout)["packages"]
    return {p["name"]: sorted(d["name"] for d in p["dependencies"]) for p in packages}


def main():
    try:
        dependencies = workspace_dependencies()
    except CargoFailed as error:
        print(f"check-architecture: {error}", file=sys.stderr)
        return 2
    broken = [
        f"{crate} (a stand-alone crate) depends on {dep} (a {PREFIX} crate)"
        for crate, depends_on in dependencies.items()
        if not crate.startswith(PREFIX)
        for dep in depends_on
        if dep.startswith(PREFIX)
    ]
    if broken:
        print("\n".join(broken))
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
