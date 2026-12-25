#!/usr/bin/env python3
"""Checks that the files and headings the project's text points at are in the repository.

The script checks:

- every `path/in/backticks` in AGENTS.md, CLAUDE.md, CONTRIBUTING.md, CODE_QUALITY.md, and
  docs/process/checks.md that looks like a repository path;
- every repository path named in .github/workflows/*.yml;
- every heading cited together with the name of its Markdown file. The citation can be in prose, a
  workflow, a script, or a comment in the code. These are the forms a citation can take:

      CONTRIBUTING.md ("Getting set up")
      CONTRIBUTING.md, "Getting set up"
      CONTRIBUTING.md, under "Getting set up"
      see "Getting set up" in CONTRIBUTING.md
      under "Getting set up" in CONTRIBUTING.md

- every citation that gives a document and the number of a section. The number of a decision record
  can replace the name of its file. These are the forms a citation can take:

      0004, section 12
      0004 (section 12)
      [0005](docs/architecture/0005-inventory.md), sections 1 and 3
      section 3 of `docs/architecture/0005-inventory.md`

  The script finds a section by its heading, such as "## 12. The rules for storage". The script
  skips a citation such as "see section 12", which names no document. Only a reader can tell which
  document the citation means.

The script looks for a cited file in the folder of the document that cites it, just as a Markdown
link would. If it finds nothing, it tries again from the root of the repository.

These pointers are plain text, and a link checker reads only links. On every change, lychee
(https://lychee.cli.rs/) checks the `[text](target)` links in Markdown and the headings those links
point to. `cargo doc` checks the links between doc comments. This script checks the paths in
backticks, the paths in the commands of a workflow, and the headings and sections cited in plain
text. Those are the pointers this project writes most, and they break silently when a file or
heading is renamed.

A path counts only if git tracks it, so a file that exists on one machine but was never
added is caught. Files staged with `git add` count as tracked. Files are read as they are on
disk; before a commit, the pre-commit framework sets unstaged edits aside first. Run it from
the repository root:

    python3 scripts/check-doc-paths.py

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import fnmatch
import posixpath
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

GUIDES = ["AGENTS.md", "CLAUDE.md", "CONTRIBUTING.md", "CODE_QUALITY.md", "docs/process/checks.md"]
WORKFLOWS = ".github/workflows/*.yml"
# The script looks for heading references in these files.
TEXT_FILES = ("*.md", "*.sh", "*.py", "*.rs", "*.toml", "*.yml", "*.yaml")
# A path: plain name parts joined by slashes, or a name with a known file ending.
PATH_LIKE = re.compile(r"^\.?[\w.-]+(/[\w.-]+)*/?$")
GLOB_LIKE = re.compile(r"^[\w.*-]+(/[\w.*-]+)*$")
FILE_ENDINGS = (".md", ".toml", ".sh", ".py", ".rs", ".yml", ".yaml", ".json", ".js", ".lock", ".txt", ".html")
# Our documents also name folders in the source of JMRI (https://www.jmri.org/). Those paths start
# with one of these.
OTHER_PROJECTS = ("java/", "xml/")
# Named on purpose but never committed: each person's private notes.
NOT_COMMITTED = ("*.local.md",)
# The check scripts' tests write broken references into throwaway repositories on purpose.
TEST_DATA = ("scripts/tests/",)

FILE_NAME = r"(?P<file>[\w./-]+\.md)`?"
# Between the words of one reference: spaces, or a line break and the comment marker that
# starts the next line of a comment.
GAP = r"[ \t]*(?:\n[ \t]*(?:#|//[/!]?)?)?[ \t]*"
HEADING = r'\\?"(?P<heading>[^"\\]{1,120})\\?"'
HEADING_REFERENCES = [
    re.compile(FILE_NAME + GAP + r"\(" + HEADING + r"\)"),
    re.compile(FILE_NAME + r"," + GAP + r"(?:under" + GAP + r")?" + HEADING),
    re.compile(r"\b(?:under|[Ss]ee)" + GAP + HEADING + GAP + r"in" + GAP + r"`?" + FILE_NAME),
]
# Our documents number whole sections only. A number such as "2.1" comes from someone else's
# standard, and the pattern skips that number.
SECTION = r"\d{1,2}\b(?!\.\d)"
SECTION_RANGE = rf"{SECTION}(?: +(?:to|through) +{SECTION})?"
LAST_SECTION = rf",? +(?:and|or) +{SECTION_RANGE}"
SECTIONS = (
    rf"\b[Ss]ection(?: +(?P<one>{SECTION})|"
    rf"s +(?P<several>{SECTION_RANGE}(?:, +{SECTION_RANGE})*(?:{LAST_SECTION})?)(?!,? +(?:(?:and|or) +)?{SECTION}))"
)
# "0042" alone can be the label of a car. After the word "record", it is a decision record.
RECORD = r"(?P<word>\b[Rr]ecord +)?\b(?P<record>00\d{2})\b(?!-)"
SECTION_REFERENCES = [
    # The pattern skips "0004, section 12 of the requirements". That section is not in 0004.
    re.compile(rf"(?:(?<![\w./:-]){FILE_NAME}(?:#[\w-]+)?\)?|{RECORD})(?:,? +| +\(){SECTIONS}(?! +of\b)"),
    re.compile(rf"{SECTIONS} +of +(?:the +)?(?:(?:\[[^]]*\]\(|`)?{FILE_NAME}|{RECORD})"),
]
# This pattern matches a line break inside a paragraph and the comment marker after it.
LINE_BREAK_IN_PARAGRAPH = re.compile(r"\n(?![ \t]*(?:#|//[/!]?)?[ \t]*\n)[ \t]*(?:#|//[/!]?)?")
LINE_BREAK_IN_COMMENT = re.compile(r"[ \t]*\n[ \t]*(?:#|//[/!]?)?[ \t]*")
MARKDOWN_HEADING = re.compile(r"^#{1,6}\s+(.+?)\s*#*\s*$")


def tracked_files():
    """The files git tracks, staged ones included, by their names as written."""
    out = subprocess.run(
        ["git", "-c", "core.quotePath=off", "ls-files", "-z"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return sorted(name for name in out.split("\0") if name)


def read_texts(files):
    """The content of each tracked text file that is on disk."""
    return {file: Path(file).read_text(encoding="utf-8") for file in files if is_text(file) and Path(file).is_file()}


def with_folders(files):
    """The tracked files, plus every folder that holds one."""
    names = set(files)
    for file in files:
        names.update(str(parent) for parent in PurePosixPath(file).parents if str(parent) != ".")
    return names


def is_tracked(path, tracked):
    path = path.rstrip("/")
    if path in tracked:
        return True
    return any(fnmatch.fnmatch(path, pattern) or path.startswith(pattern + "/") for pattern in NOT_COMMITTED)


def untracked_message(where, path):
    return f"{where}: `{path}` is not tracked by git; `git add` it if it belongs in the repository, or fix the name"


def looks_like_repo_path(text):
    """True for `dir/file`, `dir/`, and `file.md`, but not for commands, globs, or URLs."""
    if text.startswith(OTHER_PROJECTS) or not PATH_LIKE.match(text):
        return False
    return "/" in text or text.endswith(FILE_ENDINGS)


def guide_problems(guide, texts, tracked):
    """The paths in a guide's backticks that git does not track."""
    if guide not in texts:
        return [f"{guide}: this guide is missing, or not tracked by git; `git add` it"]
    spans = re.findall(r"`([^`\n]+)`", texts[guide])
    paths = sorted({s for s in spans if looks_like_repo_path(s) and not is_tracked(s, tracked)})
    return [untracked_message(guide, path) for path in paths]


def workflow_paths(text, top_level):
    """The words in a workflow that name something in the repository.

    A workflow is mostly commands, so only a word that starts with the name of something at
    the repository's top level is taken for a path. A glob is kept as it is.
    """
    for word in re.split(r"[\s\"'=,;()<>|]+", text):
        word = word.rstrip(":.")
        if "$" in word or word.split("/")[0] not in top_level:
            continue
        is_glob = "*" in word and GLOB_LIKE.match(word)
        if is_glob or looks_like_repo_path(word):
            yield word


def workflow_problems(workflow, texts, tracked_files, tracked):
    """The repository paths and globs in a workflow that match nothing git tracks."""
    problems = []
    top_level = {name.split("/")[0] for name in tracked_files}
    for path in sorted(set(workflow_paths(texts[workflow], top_level))):
        if "*" in path and not fnmatch.filter(tracked_files, path):
            problems.append(f"{workflow}: `{path}` matches no file git tracks")
        elif "*" not in path and not is_tracked(path, tracked):
            problems.append(untracked_message(workflow, path))
    return problems


def headings(markdown):
    """The text of every heading in a Markdown file, leaving out code blocks."""
    found, in_code = set(), False
    for line in markdown.splitlines():
        if line.lstrip().startswith("```"):
            in_code = not in_code
            continue
        match = MARKDOWN_HEADING.match(line)
        if match and not in_code:
            found.add(match.group(1))
    return found


def resolve(name, referrer, texts):
    """The tracked Markdown file a reference names: beside the referrer first, then from the root."""
    beside = posixpath.normpath(PurePosixPath(referrer).parent / name)
    for candidate in (beside, name):
        if candidate in texts:
            return candidate
    return None


def heading_problems(file, texts):
    """The heading references in a file whose Markdown file or heading does not exist."""
    problems = []
    text = texts[file]
    for pattern in HEADING_REFERENCES:
        for match in pattern.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            name = match.group("file")
            heading = LINE_BREAK_IN_COMMENT.sub(" ", match.group("heading"))
            target = resolve(name, file, texts)
            if target is None:
                problems.append(f"{file}:{line}: `{name}` is not a Markdown file git tracks")
            elif heading not in headings(texts[target]):
                problems.append(f'{file}:{line}: {target} has no heading "{heading}"')
    return problems


def record_file(number, texts):
    """The tracked file of the decision record with this number."""
    records = fnmatch.filter(texts, f"docs/architecture/{number}-*.md")
    return records[0] if records else None


def cited_sections(match):
    """The numbers of the sections a reference cites. "Sections 4 to 6" cites 4, 5, and 6."""
    for first, last in re.findall(r"(\d+)(?: +(?:to|through) +(\d+))?", match.group("one") or match.group("several")):
        yield from range(int(first), int(last or first) + 1)


def section_numbers(markdown):
    """The numbers of the sections in a Markdown file. The title of a record, "0004. ...", is not one."""
    numbered = (re.match(r"([1-9]\d?)\. ", heading) for heading in headings(markdown))
    return {int(match.group(1)) for match in numbered if match}


def section_problems(file, texts):
    """The section references in a file that name a missing document or a missing section."""
    problems = []
    # Inside a paragraph, every line break and comment marker becomes spaces, one for each
    # character. A citation stays at the same place in the text, so the script can count the lines
    # above it.
    text = LINE_BREAK_IN_PARAGRAPH.sub(lambda gap: " " * len(gap.group()), texts[file])
    matches = [match for pattern in SECTION_REFERENCES for match in pattern.finditer(text)]
    end = 0
    for match in sorted(matches, key=lambda match: match.start()):
        # In "section 12 of 0004, section 5", the script checks only section 12.
        if match.start() < end:
            continue

        end = match.end()
        where = f"{file}:{texts[file].count(chr(10), 0, match.start()) + 1}"
        name, record = match.group("file"), match.group("record")
        target = record_file(record, texts) if record else resolve(name, file, texts)
        if target is None and name:
            problems.append(f"{where}: `{name}` is not a Markdown file git tracks")
            continue

        if target is None and match.group("word"):
            problems.append(f"{where}: there is no decision record {record}")

        if target is None:
            continue

        for number in sorted(set(cited_sections(match)) - section_numbers(texts[target])):
            problems.append(f"{where}: {target} has no section {number}")
    return problems


def is_text(file):
    return any(fnmatch.fnmatch(file, pattern) for pattern in TEXT_FILES)


def main():
    files = tracked_files()
    tracked = with_folders(files)
    texts = read_texts(files)

    problems = []
    for guide in GUIDES:
        problems += guide_problems(guide, texts, tracked)
    for workflow in fnmatch.filter(texts, WORKFLOWS):
        problems += workflow_problems(workflow, texts, files, tracked)
    for file in texts:
        if not file.startswith(TEST_DATA):
            problems += heading_problems(file, texts) + section_problems(file, texts)

    if problems:
        print("\n".join(problems))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
