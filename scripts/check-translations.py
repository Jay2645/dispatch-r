#!/usr/bin/env python3
"""Finds messages that are in the American English files but missing from another language.

compare-locales (https://github.com/mozilla/compare-locales) compares the text files. When a message
is missing, compare-locales reports it and still exits with status 0. The newer moz.l10n
(https://github.com/mozilla/moz.l10n) also exits with status 0. This script fails if a message is
missing, has a mistake, or is no longer in the American English files. It also fails if a language
has text files but is not listed in l10n.toml, because compare-locales would skip that language.

Run it from the repository root:

    pre-commit run check-translations --all-files

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import json
import subprocess
import sys
from pathlib import Path

PROBLEMS = ("missing", "errors", "warnings", "obsolete")


def compare(*options):
    command = ["compare-locales", *options, "l10n.toml", "."]
    # If a text file has a mistake, compare-locales exits with status 1. Its report lists the
    # mistake.
    return subprocess.run(command, stdout=subprocess.PIPE, text=True, check=False).stdout


def main():
    [report] = json.loads(compare("--json", "-"))
    counts = report["summary"]
    languages = {folder.name for folder in Path("crates").glob("*/i18n/*")}
    unlisted = sorted(languages - counts.keys())

    for language in unlisted:
        print(f"{language} has text files. Add it to `locales` in l10n.toml.")

    incomplete = any(count[problem] for count in counts.values() for problem in PROBLEMS)

    if incomplete:
        print(compare())

    return 1 if unlisted or incomplete else 0


if __name__ == "__main__":
    sys.exit(main())
