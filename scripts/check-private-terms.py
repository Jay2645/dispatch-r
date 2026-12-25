#!/usr/bin/env python3
"""Fails when a file, a file name, or a commit message holds a word from the owner's private list.

The owner lists personal details that must never be committed, such as names, places, host
names, and addresses. The list is in docs/process/private-terms.local.md. To use another file, set
DISPATCH_R_PRIVATE_TERMS to its path. The list starts after a line that holds only `---`. Write
each term on a line of its own. The list itself is never committed. If this computer has no list,
the check prints a note and passes. Run it from the repository root:

    python3 scripts/check-private-terms.py
    python3 scripts/check-private-terms.py --message .git/COMMIT_EDITMSG

The script searches every file that git tracks. It also searches new files. If git ignores a new
file, the script skips that file. In each file, the script searches both the file's name and its
text. If the script finds a NUL byte in a file, it searches only the file's name. Images and other
binary files contain NUL bytes. For a symbolic link, the script searches the path stored in the
link. If you pass --message, the script searches only the commit message in the file you name.

Lists every found problem. If anything is wrong, the script exits with status 1.
If the list cannot be read, the script exits with status 2.

Upper and lower case count as the same. The script looks for each term in one of two ways:
  - Some terms start or end with punctuation. Examples are `10.0.` and `/home/someone/`. The
    script finds these terms even in the middle of a longer address or path.
  - For any other term, the script splits the text into words and looks for the term among them.
    First, the script splits the text at spaces, punctuation, and other symbols. Then it goes back
    to the original text and splits it again. This time, it also splits between a lowercase letter
    and an uppercase letter, and between a letter and a digit. If the term is "name", the script
    finds it in `sample_for_name`, `nameLayout`, `NAME_HOST`, and `name2`. The script does not
    find it in "rename".

The script allows a term in the copyright line of a license file. It also allows a term in two
web addresses. Cargo.toml lists them as `repository` and `mirror`. If a line contains one of these
addresses, the script ignores the address and searches the rest of the line.

gitleaks (https://github.com/gitleaks/gitleaks) and git-secrets
(https://github.com/awslabs/git-secrets) search for regular expressions. To use one of them, we
would have to turn our list of words into patterns before every run. A pattern for a short name like
"Al" would also find it inside "signal". A pattern for the whole word "Al" would miss "alLayout".
This script splits "alLayout" into "al" and "Layout", then looks for each word in our list.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

DEFAULT_LIST = "docs/process/private-terms.local.md"
LICENSE_FILES = {"LICENSE-MIT", "LICENSE-APACHE"}
# Lock files are written by tools and are mostly hashes, in which a short term turns up by
# chance.
LOCK_FILES = {"Cargo.lock", "package-lock.json"}
SCISSORS = "# ------------------------ >8 ------------------------"
GUIDE = '"Write for someone who has only this repository"'


class ListError(Exception):
    """The private list was named but cannot be read, or holds no terms."""


def read_terms(path):
    """The terms below the first line holding only `---`."""
    try:
        lines = Path(path).read_text(encoding="utf-8-sig").splitlines()
    except (OSError, UnicodeDecodeError) as error:
        raise ListError(f"cannot read the private list {path}: {error}") from error
    stripped = [line.strip() for line in lines]
    if "---" not in stripped:
        raise ListError(f"{path} has no line holding only ---; put the terms one per line below one")
    terms = [term for term in stripped[stripped.index("---") + 1 :] if term]
    if not terms:
        raise ListError(f"{path} holds no terms below its --- line")
    return terms


def words(text, split_case):
    """The lowercase words of a text, split at non-letters and, if asked, at lower-to-upper."""
    if split_case:
        text = re.sub(r"([a-z])([A-Z])", r"\1 \2", text)
        text = re.sub(r"([A-Z])([A-Z][a-z])", r"\1 \2", text)
        text = re.sub(r"([A-Za-z])([0-9])|([0-9])([A-Za-z])", r"\1\3 \2\4", text)
    return [word.lower() for word in re.split(r"[^A-Za-z0-9]+", text) if word]


def holds(sequence, part):
    """Whether `part` appears in `sequence` as consecutive items."""
    return any(sequence[i : i + len(part)] == part for i in range(len(sequence) - len(part) + 1))


class Matcher:
    """Finds the listed terms in a line of text."""

    def __init__(self, terms):
        is_word = re.compile(r"^[A-Za-z0-9](.*[A-Za-z0-9])?$")
        self.prefixes = [term.lower() for term in terms if not is_word.match(term)]
        # If a term starts and ends with a letter or a digit, the script splits
        # the term in the same two ways as the text. If a term has only digits,
        # the script looks for it only in the first split. The second split
        # would find `1234` inside a hash such as `a1234b`.
        self.words = [
            (words(term, False), None if term.isdigit() else words(term, True)) for term in terms if is_word.match(term)
        ]

    def matches(self, text):
        lowered = text.lower()
        if any(prefix in lowered for prefix in self.prefixes):
            return True
        plain, split = words(text, False), words(text, True)
        for plain_term, split_term in self.words:
            if holds(plain, plain_term):
                return True
            if split_term and (holds(split, split_term) or holds(split, plain_term)):
                return True
        return False


def without_addresses(text, addresses):
    """Removes the addresses of this project from the text. Upper and lower case count as the same."""
    for address in addresses:
        text = re.sub(re.escape(address) + r"(?![A-Za-z0-9_-])", " ", text, flags=re.IGNORECASE)
    return text


def project_addresses():
    """Lists the `repository` and `mirror` values in Cargo.toml."""
    try:
        cargo = Path("Cargo.toml").read_text(encoding="utf-8")
    except OSError:
        return []
    return re.findall(r'^(?:repository|mirror) = "(.+)"$', cargo, re.MULTILINE)


def files_to_read():
    """Every file git tracks or would track."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        capture_output=True,
        check=True,
    ).stdout
    return sorted({os.fsdecode(name) for name in listed.split(b"\0") if name})


def hits_in_file(name, matcher, addresses):
    """Lists every line that has a private term in it, as `name:line: text`. The file's name counts as line 0."""
    found = []
    if matcher.matches(name):
        found.append(f"{name}:0: (the file's name)")
    if Path(name).name in LOCK_FILES:
        return found
    path = Path(name)
    if path.is_symlink():
        content = os.fsencode(os.readlink(path))
    else:
        try:
            content = path.read_bytes()
        except (FileNotFoundError, IsADirectoryError):
            # A submodule is a folder, but Git lists it like a file.
            return found
        except OSError as error:
            return [*found, f"{name}:0: could not be read: {error}"]
    if b"\0" in content:
        return found
    for number, line in enumerate(content.decode("utf-8", "replace").splitlines(), 1):
        if name in LICENSE_FILES and line.startswith("Copyright"):
            continue
        if matcher.matches(without_addresses(line, addresses)):
            found.append(f"{name}:{number}: {line.strip()}")
    return found


def hits_in_message(path, matcher, addresses):
    """Each line of a commit message that holds a term. Lines starting with `#` are checked too,
    since git keeps them with `-m`; the diff that `git commit -v` adds below git's scissors line
    is not part of the message."""
    found = []
    for line in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        if line == SCISSORS:
            break
        if matcher.matches(without_addresses(line, addresses)):
            found.append(f"commit message: {line}")
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--message", help="check this commit message file instead of the files")
    args = parser.parse_args()
    named = os.environ.get("DISPATCH_R_PRIVATE_TERMS")
    path = named or DEFAULT_LIST
    if not named and not Path(path).exists():
        print(f"check-private-terms: no private list at {path}; nothing searched", file=sys.stderr)
        return 0
    try:
        matcher = Matcher(read_terms(path))
    except ListError as error:
        print(f"check-private-terms: {error}", file=sys.stderr)
        return 2
    addresses = project_addresses()
    if args.message:
        hits = hits_in_message(args.message, matcher, addresses)
    else:
        hits = [hit for name in files_to_read() for hit in hits_in_file(name, matcher, addresses)]
    if not hits:
        return 0
    print("\n".join(hits), file=sys.stderr)
    print(f"\ncheck-private-terms: the lines above hold a word from the private list in {path}.", file=sys.stderr)
    print(
        'Use a made-up example instead. See CONTRIBUTING.md, "Write for someone who has only this repository".',
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
