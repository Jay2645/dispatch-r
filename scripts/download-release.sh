#!/bin/sh
# Downloads one release of JMRI (https://www.jmri.org/), checks it, and unpacks
# it into a folder. The unpacked release is in the JMRI folder there. Usage:
#
#     sh scripts/download-release.sh <tag, or "newest"> <folder>
#
# The script uses the command line tool of GitHub (https://github.com/), which needs
# GH_TOKEN. It only adds files to the folder that you name.

set -eu

if [ $# -ne 2 ]; then
    echo 'usage: sh scripts/download-release.sh <tag, or "newest"> <folder>' >&2
    exit 2
fi

repository=JMRI/JMRI
tag=$1
if [ "$tag" = newest ]; then
    tag=$(gh release view --repo "$repository" --json tagName --jq .tagName)
fi

mkdir -p "$2"
cd "$2"
gh release download "$tag" --repo "$repository" --pattern 'JMRI.*.tgz' --clobber
file=$(ls JMRI.*.tgz)
# JMRI publishes the checksums of its downloads in the release notes.
sum=$(gh release view "$tag" --repo "$repository" --json body --jq .body | grep -F "$file" | grep -oE '[0-9a-f]{64}')
echo "$sum  $file" | sha256sum --check
tar -xzf "$file"
