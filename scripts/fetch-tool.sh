#!/bin/sh
# Downloads a release archive (.tar.gz), refuses it unless its SHA-256 is the
# one given, and unpacks one program from it into a folder. The automatic
# checks use it for tools that taiki-e/install-action does not carry. With
# --dry-run it downloads and checks the archive and prints where the program
# would go, but writes nothing. Usage:
#
#     sh scripts/fetch-tool.sh [--dry-run] <folder> <archive URL> <sha256> <program's path in the archive>
#
# Each of the other ways to install these tools has a drawback:
#
# - lychee-action and gitleaks-action run someone else's code inside the job.
#   gitleaks-action also needs a license key when an organization owns the
#   repository.
# - actionlint has a download script. The job would download that script and run
#   it without checking its hash.
# - taiki-e/install-action has a list of tools. It uses cargo-binstall to
#   install any other tool, and we cannot give cargo-binstall a hash to check.
# - aqua and ubi are tools that we would have to install first. aqua also needs
#   a registry and checksum files, and ubi picks the file to download by its
#   name.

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
    echo "fetch-tool: unpacked $member from the archive to $program, but the file is empty" >&2
    exit 1
fi
