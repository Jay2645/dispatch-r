#!/bin/sh
# Tests check-crate-lints.sh on a throwaway workspace with one crate. Run it
# from the repository root:
#
#     sh scripts/tests/test-check-crate-lints.sh

set -u

check=$(pwd)/scripts/check-crate-lints.sh
workspace=$(mktemp -d)
trap 'rm -rf "$workspace"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$workspace" || exit 2
mkdir -p crates/roster

# Writes a workspace and a crate that follow every rule.
write_manifests() {
    cat >Cargo.toml <<'END'
[workspace]
members = ["crates/*"]

[workspace.package]
version = "0.0.1"
categories = [
    "games",
]

[workspace.lints.rust]
unsafe_code = "forbid"
END
    cat >crates/roster/Cargo.toml <<'END'
[package]
name = "roster"
version.workspace = true
# The oldest Rust that builds it.
rust-version = "1.86"
categories.workspace = true

[lints]
workspace = true
END
}

# `expect_refused FILE FROM TO NAMED` puts TO in place of FROM in the file. The
# check must then exit 1 with a line that starts with the file and holds NAMED.
expect_refused() {
    write_manifests
    sed "s/$2/$3/" "$1" >changed
    mv changed "$1"
    said=$(sh "$check" 2>&1)
    [ $? -eq 1 ] || fail "does not exit 1 with '$2' changed to '$3'"
    case $said in "$1: "*"$4"*) ;; *) fail "does not name $4 in $1: $said" ;; esac
}

write_manifests
said=$(sh "$check" 2>&1) || fail "refuses a crate that follows the rules: $said"

crate=crates/roster/Cargo.toml
expect_refused $crate '^rust-version.*' '' rust-version
expect_refused $crate '^rust-version.*' 'rust-version.workspace = true' rust-version
expect_refused $crate '^version.*' '' version.workspace
expect_refused $crate '^version.*' 'version.workspace = false' version.workspace
expect_refused $crate '^categories.*' '' categories.workspace
expect_refused $crate '^workspace = true' 'unsafe_code = "allow"' '[lints]'
expect_refused Cargo.toml '^\[workspace\.package\]' '&  # shared' workspace.package
expect_refused Cargo.toml '"forbid"' '"deny"' unsafe_code

[ "$failures" -eq 0 ] || exit 1
echo "test-check-crate-lints: ok"
