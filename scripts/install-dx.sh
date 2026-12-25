#!/bin/sh
# Downloads dx into a folder. dx is the command-line tool that builds Dioxus
# (https://dioxuslabs.com/) apps. The automatic checks and the Dockerfile both
# use this script, so they build the web page with the same dx. The version of dx
# has to match the version of dioxus in Cargo.lock. The script compares each
# download with a checksum. For a new version of dx, copy the new checksums from
# the .sha256 files on the release page of Dioxus. With --dry-run, the script
# downloads dx, checks the download, and prints where dx would go. Usage:
#
#     sh scripts/install-dx.sh [--dry-run] <folder>

set -eu

version=0.7.10

dry_run=
if [ "${1:-}" = --dry-run ]; then
    dry_run=--dry-run
    shift
fi
if [ $# -ne 1 ]; then
    echo "usage: sh scripts/install-dx.sh [--dry-run] <folder>" >&2
    exit 2
fi

machine=$(uname -m)
case $machine in
x86_64) sum=4363e4ed2a3f1eb7f4d38d2d59aed59ce43271c44c16b425e92c89a64761fbe7 ;;
aarch64) sum=8f1a17d3218700ffbe15e6540d936a178b2556fc801121a31082e3ba4ab9ef55 ;;
*)
    echo "install-dx: this script cannot install dx on a $machine computer" >&2
    exit 1
    ;;
esac

# Do not put quotes around $dry_run. If it is empty, the quotes would pass an
# empty argument to fetch-tool.sh.
sh "$(dirname "$0")/fetch-tool.sh" $dry_run "$1" \
    "https://github.com/DioxusLabs/dioxus/releases/download/v$version/dx-$machine-unknown-linux-gnu.tar.gz" \
    "$sum" dx
