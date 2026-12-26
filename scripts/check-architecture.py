#!/usr/bin/env python3
"""Checks that no stand-alone crate depends on a Dispatch-R crate.

A stand-alone crate has no `dispatchrr-` prefix in its name. It holds a protocol
or a file format that anyone can reuse. For this reason, the crate must have
nothing in it about Dispatch-R. See "Crates" in CONTRIBUTING.md. Run the script
from the repository root (it needs cargo):

    python3 scripts/check-architecture.py

Lists every found problem. If anything is wrong, the script exits with status 1.
If cargo is missing or fails, the script prints cargo's error and exits with status 2.

Similar tools: cargo-deny's [bans] can list the crates that may depend on
another crate. We would have to write that list by hand for every Dispatch-R
crate. If someone added a crate and forgot to list it, cargo-deny would not
catch the mistake. cargo-guppy is a library for querying the dependency graph.
To use cargo-guppy, we would have to write a Rust (https://www.rust-lang.org/)
program that does the same work as this script. cargo-hakari builds
workspace-hack crates, and cargo-modules draws the modules inside one crate.
Those two have no rules about which crate may depend on which. cargo-strata
(https://crates.io/crates/cargo-strata) does the same check as this script. In
December 2026, cargo-strata was three months old and had few users. If this
script ever needs a change, replace the script with cargo-strata. This script
reads `cargo metadata` and applies the rule to each crate by its name. If
someone adds a crate to the workspace, the script checks that crate too.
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
