#!/bin/sh
# Tests the hooks jmri-names, jmri-code-names, and copyleft-headers in
# .pre-commit-config.yaml on a throwaway repository. It needs pre-commit. Run
# it from the repository root:
#
#     sh scripts/tests/test-copied-work.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP

config=$(pwd)/.pre-commit-config.yaml
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$repo" || exit 2
git init -q .
cp "$config" .
git add .pre-commit-config.yaml

# `expect STATUS HOOK FILE TEXT` runs one hook on one file that holds the text.
expect() {
    mkdir -p "$(dirname "$3")"
    printf '%s\n' "$4" >"$3"
    git add "$3"
    said=$(pre-commit run "$2" --files "$3" 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "$2 exits $status, not $1, for $3 holding '$4': $said"
    # A hook that is missing exits 1 too, but only one that ran gives its ID.
    case "$1$said" in 0* | *"hook id: $2"*) ;; *) fail "$2 did not run" ;; esac
    git rm -q -f "$3"
}

expect 1 jmri-names crates/jmri-panels/src/lib.rs text
expect 1 jmri-names crates/dispatchrr-shop/src/decoder_pro.rs text
expect 1 jmri-names web/DecoderPro.html text
expect 1 jmri-names crates/jmri-records-extra/README.md text
expect 0 jmri-names crates/jmri-records/README.md text
expect 0 jmri-names crates/dispatchrr-jmri-storage/README.md text
expect 0 jmri-names docs/reference/jmri-panel-files.md text
expect 0 jmri-names crates/shop/tests/Example.jmri/profile/profile.properties text
expect 0 jmri-names crates/dispatchrr-shop/src/decoder_programming.rs text

expect 1 jmri-code-names crates/shop/Cargo.toml 'name = "jmri-roster"'
expect 1 jmri-code-names crates/shop/Cargo.toml 'name = "jmri-records-extra"'
expect 0 jmri-code-names crates/jmri-records/Cargo.toml 'name = "jmri-records"'
expect 0 jmri-code-names crates/dispatchrr-jmri-storage/Cargo.toml 'name = "dispatchrr-jmri-storage"'
expect 1 jmri-code-names crates/shop/src/lib.rs 'pub(crate) mod jmri_roster {'
expect 0 jmri-code-names crates/shop/src/lib.rs 'mod decoder_programming;'
expect 0 jmri-code-names crates/shop/src/lib.rs '//! Reads and writes JMRI folders.'

# The source files of JMRI (https://www.jmri.org/) and DCC-EX
# (https://dcc-ex.com/) start with headers like these. Some JMRI files have no
# header. The hook finds those by a line that starts with "package jmri".
expect 1 copyleft-headers crates/shop/src/lib.rs '// This file is part of JMRI.'
expect 1 copyleft-headers crates/shop/src/lib.rs \
    ' * JMRI is free software; you can redistribute it and/or modify it under the'
expect 1 copyleft-headers crates/shop/src/lib.rs \
    ' *  This is free software: you can redistribute it and/or modify'
expect 1 copyleft-headers crates/shop/src/lib.rs '// SPDX-License-Identifier: GPL-2.0-only'
expect 1 copyleft-headers crates/shop/Car.java 'package jmri.jmrit.operations.rollingstock.cars;'
expect 0 copyleft-headers crates/shop/src/lib.rs '// SPDX-License-Identifier: MIT OR Apache-2.0'
expect 0 copyleft-headers decoders/example.xml '<!-- The original content comes from JMRI (jmri.org). -->'

[ "$failures" -eq 0 ] || exit 1
echo "test-copied-work: ok"
