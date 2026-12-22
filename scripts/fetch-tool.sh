#!/bin/sh
# Downloads a release archive (.tar.gz), refuses it unless its SHA-256 is the
# one given, and unpacks one program from it into a folder. The automatic
# checks use it for tools that taiki-e/install-action does not carry. With
# --dry-run it downloads and checks the archive and says where it would write
# the program, but writes nothing. Usage:
#
#     sh scripts/fetch-tool.sh [--dry-run] <folder> <archive URL> <sha256> <program's path in the archive>
#
# Each tool's published installer works in a different way. lychee-action and
# gitleaks-action run a third party's action code inside the job
# (gitleaks-action also needs a license key for an organization's repositories),
# and actionlint's download script is fetched and run from the network.
# taiki-e/install-action, used for every tool it carries, falls back to
# cargo-binstall for the rest, which checks no hash we chose. aqua and ubi are
# installers of their own to set up first: aqua with its registry and checksum
# files, ubi picking a release asset by name. This script covers the tools that
# install-action lacks. The workflow gives it the address of one archive and the
# SHA-256 that the archive must match.

set -eu

dry_run=no
if [ "${1:-}" = --dry-run ]; then
    dry_run=yes
    shift
fi
if [ $# -ne 4 ]; then
    echo "usage: sh scripts/fetch-tool.sh [--dry-run] <folder> <archive URL> <sha256> <program's path in the archive>" >&2
    exit 2
fi
folder=$1
url=$2
sum=$3
member=$4
program=$folder/${member##*/}

archive=$(mktemp)
trap 'rm -f "$archive"' EXIT
curl -sSfL --proto '=https' -o "$archive" "$url"
if ! echo "$sum  $archive" | sha256sum -c --status -; then
    echo "fetch-tool: $url does not have the expected SHA-256; refusing it" >&2
    exit 1
fi
if ! tar -tzf "$archive" | grep -qxF "$member"; then
    echo "fetch-tool: $url has no $member" >&2
    exit 1
fi
if [ "$dry_run" = yes ]; then
    echo "fetch-tool: $url checks out; would write $program"
    exit 0
fi
tar -xzf "$archive" -O "$member" >"$program"
chmod +x "$program"
if [ ! -s "$program" ]; then
    echo "fetch-tool: $program is empty after unpacking" >&2
    exit 1
fi
