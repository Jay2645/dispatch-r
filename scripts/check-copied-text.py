#!/usr/bin/env python3
"""Finds text copied from JMRI (https://www.jmri.org/).

The script fails if one of our files shares ten or more words in a row with JMRI. Every tracked file
is compared with the Java files, sample scripts, help pages, and screen text of JMRI. The argument
is a clone of JMRI, kept outside this repository. Run the script from the repository root:

    python3 scripts/check-copied-text.py ../JMRI

Case, punctuation, and line breaks are ignored, so a sentence in a comment matches the same sentence
on a help page. When a match turns up, write the sentence again in your own words.

Similar tools are jscpd (https://github.com/kucherenko/jscpd) and passim. jscpd compares code
between files of one language, so a code comment is never compared with a help page. passim finds
repeated passages in large collections of books, and needs Apache Spark. This check compares files
of any type and needs only Python (https://www.python.org/).
"""

import argparse
import re
import subprocess
import sys
from itertools import groupby
from pathlib import Path

# Phrases of eight or nine words turn up in both projects by chance, such as
# "on the programming track or on the main".
RUN = 10
WORD = re.compile(r"[a-z0-9]+(?:'[a-z]+)?")
# A script has to import each part of JMRI by its exact name, so import lines are skipped.
IMPORT = re.compile(r"^[#\s]*from [\w.]+ import .*$", re.MULTILINE)
URL = re.compile(r"https?://\S+")
# An HTML tag, or a line break or tab written as "\n" or "\t" in a string.
MARKUP = re.compile(r"</?[a-zA-Z][^<>]*>|\\[nt]")
THEIR_TEXT = ("java/src/**/*.java", "java/src/**/*.properties", "jython/**/*.py", "help/en/**/*.*html")
# These files of ours share words with JMRI on purpose. JMRI and Dispatch-R each include a copy of
# the Apache license. test-copied-work.sh has a copy of JMRI's license header, because the test
# proves that the header is refused.
SKIPPED = (":!LICENSE-APACHE", ":!scripts/tests/test-copied-work.sh")


def words(text):
    return WORD.findall(URL.sub(" ", text.lower()).replace("\N{RIGHT SINGLE QUOTATION MARK}", "'"))


def runs(found):
    return [tuple(found[start : start + RUN]) for start in range(len(found) - RUN + 1)]


def only_counts(run):
    """Returns true for numbers in counting order, like "10 11 12". Many lists in JMRI and Dispatch-R count like this."""
    first = run[0]
    return first.isdigit() and run == tuple(str(int(first) + step) for step in range(len(run)))


def our_files():
    listing = subprocess.run(["git", "ls-files", "-z", "--", ".", *SKIPPED], capture_output=True, text=True, check=True)
    # A submodule is a folder, but Git lists it like a file.
    files = [name for name in listing.stdout.split("\0") if Path(name).is_file()]
    return {name: words(Path(name).read_text(errors="replace")) for name in files}


def jmri_file_for_each_shared_run(folder, our_runs):
    sources = {}
    paths = sorted(path for pattern in THEIR_TEXT for path in folder.glob(pattern))

    if not paths:
        sys.exit(f"check-copied-text: {folder} has none of JMRI's text.")

    for path in paths:
        text = MARKUP.sub(" ", IMPORT.sub(" ", path.read_text(errors="replace")))

        for run in our_runs.intersection(runs(words(text))):
            sources.setdefault(run, path.relative_to(folder))

    return sources


def shared_passages(found, sources):
    for copied, group in groupby(enumerate(runs(found)), key=lambda item: item[1] in sources):
        if not copied:
            continue

        matches = list(group)
        start, first = matches[0]
        yield sources[first], " ".join(found[start : start + len(matches) + RUN - 1])


def main():
    parser = argparse.ArgumentParser(description="Looks for text copied from JMRI.")
    parser.add_argument("jmri", type=Path, help="a clone of JMRI")
    folder = parser.parse_args().jmri
    ours = our_files()
    our_runs = {run for found in ours.values() for run in runs(found) if not only_counts(run)}
    sources = jmri_file_for_each_shared_run(folder, our_runs)
    copied = [(name, *passage) for name, found in ours.items() for passage in shared_passages(found, sources)]

    for name, source, text in copied:
        print(f'check-copied-text: {name} repeats JMRI\'s {source}: "{text}"')

    return 1 if copied else 0


if __name__ == "__main__":
    sys.exit(main())
