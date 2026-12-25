#!/bin/sh
# Checks the license and the source of every crate that we depend on, and looks
# for crates that deny.toml bans. A git hook runs this script before a push that
# changes a Cargo.toml, Cargo.lock, or deny.toml. If cargo-deny
# (https://github.com/EmbarkStudios/cargo-deny) is not installed, the script
# prints how to install it, and you can still push. GitHub (https://github.com/)
# runs the same check on every pull request. Run this script from the repository
# root:
#
#     sh scripts/check-dependencies.sh
#
# pre-commit gives the pushed commit in PRE_COMMIT_TO_REF. Without that setting,
# the script checks the newest commit.
#
# We compared two other ways to run cargo-deny. The first is the hook for
# pre-commit (https://pre-commit.com) that comes with cargo-deny. That hook
# builds cargo-deny on each computer before the first push. The build took two
# minutes on four processor cores. If the build fails, the push fails too. The
# second is a package for Python (https://www.python.org/), at
# https://pypi.org/project/cargo-deny/. In December 2026, its newest release was
# three years old.

set -eu

if ! command -v cargo-deny >/dev/null; then
    echo "cargo-deny is not installed, so only GitHub will check the crates. To install it, run \`cargo install --locked cargo-deny\`."
    exit 0
fi

# The folder can have changes that are not in the pushed commit. A copy of the
# commit has none of them.
copy=$(mktemp -d)
trap 'rm -rf "$copy"' EXIT
git archive "${PRE_COMMIT_TO_REF:-HEAD}" | tar -x -C "$copy"
cd "$copy"

# If we use two versions of a crate, cargo-deny prints a long warning. This log
# level hides the warnings and shows the errors. The check leaves out the
# security advisories. A new advisory could stop a push that has nothing to do
# with it.
cargo-deny --log-level error check bans sources licenses
