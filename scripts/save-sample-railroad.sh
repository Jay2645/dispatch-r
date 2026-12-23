#!/bin/sh
# The tests of model-railroad-records read made-up railroads that were saved by
# JMRI (https://www.jmri.org/). This script builds the railroads again in JMRI,
# without opening a window, and replaces the saved files in the repository. With
# --dry-run, the script runs JMRI and only lists the files that would be
# replaced. Usage:
#
#     sh scripts/save-sample-railroad.sh [--dry-run] <JMRI folder>
#
# The JMRI folder is the unpacked download of a JMRI release. The folder has
# jmri.jar in it.

set -eu

copy="cp -v"
if [ "${1:-}" = --dry-run ]; then
    copy="echo would replace:"
    shift
fi
if [ $# -ne 1 ] || [ ! -f "$1/jmri.jar" ]; then
    echo "usage: sh scripts/save-sample-railroad.sh [--dry-run] <JMRI folder>" >&2
    exit 2
fi
jmri=$(cd "$1" && pwd)
layouts=$(cd "$(dirname "$0")/../crates/model-railroad-records/tests/layouts" && pwd)

# JMRI gets empty settings folders, so the script never opens or changes the
# railroad of the person who runs it.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# PanelPro sets up the roster when it starts. The script runs JMRI without
# PanelPro, so these lines set up the roster.
start='import jmri, sys
from jmri.jmrit.roster import RosterConfigManager
jmri.InstanceManager.setDefault(RosterConfigManager, RosterConfigManager())
execfile(sys.argv[1])'

# Runs a script in JMRI. The first argument names the layout folder, and the
# second names the script in that folder.
run_in_jmri() {
    mkdir -p "$work/$1"
    (cd "$jmri" && java -Djava.awt.headless=true -Djmri.prefsdir="$work/$1" \
        -Dpython.cachedir="$work/python" -Dpython.cachedir.skip=false \
        -cp "jmri.jar:lib/*" org.python.util.jython -c "$start" "$layouts/$1/$2")
}

# Takes the name of a layout folder, and replaces each file there with the file
# of the same name that JMRI saved. If JMRI saved a file that the layout folder
# does not have, the file is not copied.
replace_files() {
    find "$layouts/$1" -name '*.xml' | while read -r file; do
        $copy "$work/$1/${file#"$layouts/$1/"}" "$file"
    done
}

run_in_jmri sample.jmri make_railroad.py
cp -R "$work/sample.jmri" "$work/sample_train.jmri"
run_in_jmri sample_train.jmri build_train.py
run_in_jmri mega.jmri make_railroad.py

replace_files sample.jmri
replace_files sample_train.jmri
replace_files mega.jmri
