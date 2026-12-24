#!/usr/bin/env python3
"""Checks that every language has a translation of every message.

compare-locales (https://github.com/mozilla/compare-locales) compares the text files. When a message
is missing, compare-locales reports it and still exits with status 0. The newer moz.l10n
(https://github.com/mozilla/moz.l10n) also exits with status 0. This script fails if a language
lacks a message or has a mistake in one. The script also fails if a language still has a message
that someone deleted from the American English files. Every language with text files has to be listed
in l10n.toml, because compare-locales skips the others.

The script also looks for `message("some-key")` and `message_with("some-key", ...)` in the code of
each crate. The script fails if the American English files do not have that key. A key has to be in
quotes so that the script can find it.

The macro in i18n-embed-fl (https://github.com/kellpossible/cargo-i18n) checks keys too, but that
macro works only with the i18n-embed loader. If a text file has a mistake, i18n-embed writes a line
to the log and carries on. Dispatch-R needs an error there, so Dispatch-R loads the text files
without i18n-embed.

Run it from the repository root:

    pre-commit run check-translations --all-files

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

PROBLEMS = ("missing", "errors", "warnings", "obsolete")
KEY_IN_CODE = re.compile(r'\bmessage(?:_with)?\(\s*"([^"]+)"')
KEY_WITHOUT_QUOTES = re.compile(r'(?<![.\w])(?<!fn )(message(?:_with)?\((?!\s*")\s*[^()]*)')
# The script skips `words.rs`. The function `message` in that file calls `message_with` with a key
# that is not in quotes.
LOOKUP_FILE = Path("crates/dispatchrr-web-shell/src/words.rs")
KEY_IN_FILE = re.compile(r"^([a-z][a-z0-9-]*) *=", re.MULTILINE)


def compare(*options):
    command = ["compare-locales", *options, "l10n.toml", "."]
    # If a text file has a mistake, compare-locales exits with status 1. Its report lists the
    # mistake.
    return subprocess.run(command, stdout=subprocess.PIPE, text=True, check=False).stdout


def find_all(pattern, files):
    texts = [file.read_text(encoding="utf-8") for file in files]
    return sorted({key for text in texts for key in pattern.findall(text)})


def main():
    [report] = json.loads(compare("--json", "-"))
    counts = report["summary"]
    languages = {folder.name for folder in Path("crates").glob("*/i18n/*")}
    unlisted = sorted(languages - counts.keys())

    for language in unlisted:
        print(f"{language} has text files. Add it to `locales` in l10n.toml.")

    folders = ("src", "examples")
    code = [file for name in folders for file in Path("crates").glob(f"*/{name}/**/*.rs")]
    screens = [file for file in code if file != LOOKUP_FILE]
    without_quotes = [(file, call) for file in screens for call in find_all(KEY_WITHOUT_QUOTES, [file])]

    for file, call in without_quotes:
        print(f'{file} calls {call}). Write the key in quotes, such as "yard-title".')

    american_keys = find_all(KEY_IN_FILE, Path("crates").glob("*/i18n/en-US/*.ftl"))
    unknown = [key for key in find_all(KEY_IN_CODE, code) if key not in american_keys]

    for key in unknown:
        print(f"The code uses the message {key}. Add it to an American English text file.")

    incomplete = any(count[problem] for count in counts.values() for problem in PROBLEMS)

    if incomplete:
        print(compare())

    return 1 if unlisted or without_quotes or unknown or incomplete else 0


if __name__ == "__main__":
    sys.exit(main())
