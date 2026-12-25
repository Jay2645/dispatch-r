#!/bin/sh
# Tests the hook base-image-digest in .pre-commit-config.yaml on a throwaway
# repository. It needs pre-commit. Run it from the repository root:
#
#     sh scripts/tests/test-base-image-digest.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP

config=$(pwd)/.pre-commit-config.yaml
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

cd "$repo" || exit 2
git init -q .
cp "$config" .
git add .pre-commit-config.yaml

# `expect STATUS LINE` writes LINE into a Dockerfile and runs the hook on that
# file. The test fails if the hook does not exit with STATUS.
expect() {
    printf '%s\n' "$2" >Dockerfile
    git add Dockerfile
    said=$(pre-commit run base-image-digest --files Dockerfile 2>&1)
    status=$?

    # If someone removes the hook, the cases that expect exit status 0 fail.
    if [ "$status" -ne "$1" ]; then
        echo "FAIL: for '$2', the exit status was $status. It should be $1. The hook said: $said"
        failures=$((failures + 1))
    fi
}

digest=sha256:0000000000000000000000000000000000000000000000000000000000000000

expect 1 'FROM debian:trixie-slim'
expect 1 'FROM docker.io/library/rust:1.100.1-trixie AS build'
expect 1 'FROM --platform=linux/arm64 debian:trixie-slim'
expect 1 'FROM ghcr.io/example/tool'
expect 1 'from debian:trixie-slim'
expect 0 "FROM debian:trixie-slim@$digest"
expect 0 "FROM --platform=linux/arm64 debian:trixie-slim@$digest AS build"
expect 0 'FROM scratch'
expect 0 'FROM build AS test'

[ "$failures" -eq 0 ] || exit 1
echo "test-base-image-digest: ok"
