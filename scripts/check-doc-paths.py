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

The script looks for a cited file in the folder of the document that cites it, just as a Markdown
link would. If it finds nothing, it tries again from the root of the repository.

These pointers are plain text, and a link checker reads only links. On every change, lychee
(https://lychee.cli.rs/) checks the `[text](target)` links in Markdown and the headings those links
point to. `cargo doc` checks the links between doc comments. This script checks the paths in
backticks, the paths in the commands of a workflow, and the headings cited in comments. Those are
the pointers this project writes most, and they break silently when a file or heading is renamed.

A path counts only if git tracks it, so a file that exists on one machine but was never
added is caught. Files staged with `git add` count as tracked. Files are read as they are on
disk; before a commit, the pre-commit framework sets unstaged edits aside first. Run it from
the repository root:

    python3 scripts/check-doc-paths.py

Lists every found problem. If anything is wrong, the script exits with status 1.
"""

import fnmatch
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
    beside = str(PurePosixPath(referrer).parent / name)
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
            problems += heading_problems(file, texts)

    if problems:
        print("\n".join(problems))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
