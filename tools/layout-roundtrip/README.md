# JMRI round trip

This tool has [JMRI](https://www.jmri.org/) load a layout folder and save it
again. It then lists every entry that JMRI changed.

Dispatch-R saves layout folders that JMRI has to be able to open. If JMRI
changes a folder that Dispatch-R wrote, read the changes. Each change is one
part of the file. JMRI saved that part differently from the way that Dispatch-R
wrote it.

## Run it

You need [Python](https://www.python.org/) 3.10 or newer and Java 21. You also
need each JMRI version that you want to try. Download each version from
[JMRI's releases page](https://github.com/JMRI/JMRI/releases) as a `.tgz` file.
Put the contents of each file into a separate folder. Give `--jmri` the folder that holds `jmri.jar`. You do not need to install JMRI.

We try Dispatch-R with JMRI 5.2, JMRI 5.16, and the newest release. In the
folder that holds Dispatch-R, run:

```sh
python3 tools/layout-roundtrip/roundtrip.py \
    --jmri <JMRI 5.2 folder> \
    --jmri <JMRI 5.16 folder> \
    --jmri <newest JMRI folder> \
    <layout folder>
```

A sample layout with a roster is in
`crates/jmri-records/tests/layouts/sample.jmri`.

To look at the files that JMRI saved, add `--keep <folder>`. The folder has to
be new or empty, and it cannot be inside your layout folder. For each version, the tool puts the saved layout and JMRI's log in that folder.

If no JMRI version changed anything, the tool exits with status 0. If any JMRI
version changed something, the tool exits with status 1. If JMRI could not be
run, or did not save the layout, the tool exits with status 2.

## Check a layout that Dispatch-R edited

Before you edit a layout, make a copy of its folder. After the edit, run:

```sh
python3 tools/layout-roundtrip/check_edited.py \
    --jmri <JMRI folder> \
    <layout folder before the edit> \
    <layout folder after the edit>
```

JMRI loads and saves both folders. If JMRI makes the same change to both
folders, the tool leaves the change out of the report. If a car or a locomotive
never had a color, JMRI 5.18 gives it the color Black. The tool also leaves this change to the
edited folder out of the report, whichever release made the change.

If a pull request changes the code that writes JMRI's files, [GitHub](https://github.com/)
runs this check. The check uses a copy of the sample layout. It runs with JMRI 5.2, 5.16,
and the newest release. See `.github/workflows/layout-round-trip.yml`.

## What happens to your layout

The tool only reads your layout folder. It works on a copy in a temporary
folder. The copy gets a new JMRI profile in place of yours. The new profile has
no connection to a layout and no setting that starts a server. The only script
that JMRI runs is the `save_again.py` script of this tool. JMRI also gets an
empty home folder of its own.

The Operations settings of a layout can name startup scripts and a startup
automation. JMRI would run them when it opens the copy. If your layout names
one, the tool stops with status 2.

The roster index and the train file can each tell JMRI to read in text from
another file. The tool cannot check that text. If either file does this, the
tool stops with status 2. It also stops if the `DOCTYPE` line of either file
holds declarations, because a declaration can name another file.

These checks may not find every way that a layout can make JMRI run a script.
Try only a layout that you trust.

If a roster entry names a file outside the `roster` folder, the tool stops with
status 2.

JMRI loads and saves the Operations files, the roster index, and the roster
entries. It does not load panels. If the layout has no
roster, the tool does not ask JMRI to make a roster. If a roster entry has no
file, the tool does not ask JMRI to make the file.

## Reading the report

Each line names a file, an entry in that file, and what changed:

```text
JMRI 5.16, number of changes: 1
  operations/OperationsCarRoster.xml: cars > car PHW200: color added as 'Black'
```

JMRI puts entries in its own order and stamps the date of the save into its
files. If JMRI only moves entries around, the report does not list the move. If two
entries in one place have the same name, the report numbers them in order. If JMRI swaps two such entries, the report lists both as changed. The
report also does not list changes to comments, to the schema that a file names,
or to the `dateUpdated` element of a roster entry.

A change does not always mean that the layout was wrong. JMRI fills in
attributes that an entry lacks. An older version of JMRI also drops attributes
that a newer version added.

## Why we wrote our own comparison

[xmldiff](https://github.com/Shoobx/xmldiff) names an entry by its position,
such as `car[3]`. A report has to name the car or locomotive. If you compare the files with
`diff`, each saved file shows a new date. The `diff` output also shows every
entry that moved.

## Tests

```sh
python3 tools/layout-roundtrip/tests/test_roundtrip.py
python3 tools/layout-roundtrip/tests/test_check_edited.py
JMRI_FOLDER=<JMRI folder> python3 tools/layout-roundtrip/tests/test_with_program.py
```

The first two commands need no JMRI. The third needs JMRI 5.16 or newer. The sample
rosters were saved by JMRI 5.18. If you use a JMRI older than 5.16, it drops
some attributes from the sample rosters.
