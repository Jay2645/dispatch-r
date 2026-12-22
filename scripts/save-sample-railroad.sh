#!/bin/sh
# The tests of model-railroad-records read a made-up railroad that was saved by
# JMRI. This script builds that railroad again in JMRI, without opening a
# window, and replaces the saved files in the repository. With --dry-run, the
# script runs JMRI and only lists the files that would be replaced. Usage:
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

# JMRI gets an empty settings folder, so the script never opens or changes the
# railroad of the person who runs it.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
settings=$work/settings
mkdir "$settings"

# PanelPro sets up the roster when it starts. The script runs JMRI without
# PanelPro, so these lines set up the roster.
start='import jmri, sys
from jmri.jmrit.roster import RosterConfigManager
jmri.InstanceManager.setDefault(RosterConfigManager, RosterConfigManager())
execfile(sys.argv[1])'

run_in_jmri() {
    (cd "$jmri" && java -Djava.awt.headless=true -Djmri.prefsdir="$settings" \
        -Dpython.cachedir="$work/python" -Dpython.cachedir.skip=false \
        -cp "jmri.jar:lib/*" org.python.util.jython -c "$start" "$1")
}

# Takes the name of a layout folder, and replaces each file there with the file
# of the same name that JMRI saved. If JMRI saved a file that the layout folder
# does not have, the file is not copied.
replace_files() {
    find "$layouts/$1" -name '*.xml' | while read -r file; do
        $copy "$work/$1/${file#"$layouts/$1/"}" "$file"
    done
}

run_in_jmri "$layouts/sample.jmri/make_railroad.py"
cp -R "$settings" "$work/sample.jmri"
run_in_jmri "$layouts/sample_train.jmri/build_train.py"
cp -R "$settings" "$work/sample_train.jmri"

replace_files sample.jmri
replace_files sample_train.jmri
