#!/usr/bin/env python3
"""Changes an old name of this project to the new name, and proves that a commit changes only the name.

    python3 scripts/rename.py app [PATH ...]      "Dispatch-R" becomes "Rail Kitten"
    python3 scripts/rename.py crates              "dispatchrr" becomes "railkitten"
    python3 scripts/rename.py wording-rules       "DispatchR" becomes "RailKitten"

The script changes the files that git tracks, and then stages them. It also renames files
and folders that have the old name. If you have changes that are not committed, it stops.
If you name files or folders, it changes the old name only there. To see the changes
first, add `--dry-run`.

The new name of the app is one letter longer, so some lines no longer fit in 80 columns.
If a line of a comment or a paragraph gets too long, the script moves its last words to
the next line. Then the script runs `cargo fmt` on the Rust (https://www.rust-lang.org/)
code.

If a branch started before the rename, keep a second clone on the main branch. Then go to
the folder of the older branch, run the script of the second clone there, and commit:

    python3 ../second-clone/scripts/rename.py crates

After that, the branch has the same names as the main branch.

To prove that a commit changes only the name, add `--check` and the two commits:

    python3 scripts/rename.py crates --check BASE NEW

The script copies the files of BASE, changes the name in the copy, and compares the
result with NEW. If anything differs, the script prints the difference and exits with
status 1.

The script leaves these names alone:

- web addresses, because the repository has to move on GitHub (https://github.com/) first
- the folder name `dispatch-r`, because Dispatch-R already saves its files in a folder
  with this name
- git settings such as `dispatchr.agent`, because people have already set them in their
  clones

repren (https://github.com/jlevy/repren) and sd (https://github.com/chmln/sd) also
replace names in many files. But if a new name makes a line of a comment too long, they
leave the line too long. They also cannot prove that a commit has no other change.

TODO: When every open branch has the new names, delete this script and its test.
"""

import argparse
import importlib.util
import re
import subprocess
import sys
import tempfile
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("comment_wrap", Path(__file__).with_name("check-comment-wrap.py"))
comment_wrap = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(comment_wrap)

WIDTH = comment_wrap.COMMENT_WIDTH
NAMES = {
    # A slash beside the name means that the name is part of a web address, so the
    # script leaves it alone. A link to a heading has the name in small letters,
    # such as `#run-dispatch-r`, so the script changes the name in those links too.
    "app": [(r"(?<!/)Dispatch-R(?!/)", "Rail Kitten"), (r"(#[\w-]*)dispatch-r\b", r"\1rail-kitten")],
    "crates": [("dispatchrr", "railkitten")],
    "wording-rules": [("DispatchR", "RailKitten")],
}
# These files have to spell out the old names.
SKIPPED = (":!scripts/rename.py", ":!scripts/tests/test-rename.py")
MARKDOWN = re.compile(r"^( *)()(?!\||#|\[[^\]]+\]:)(\S.*)$")
# These patterns find the words in a line of Markdown. In a comment, they find the
# words after the `#`.
PROSE_IN = {
    ".md": MARKDOWN,
    **dict.fromkeys((".ftl", ".py", ".toml", ".yml", ".yaml"), re.compile(r"^( *)(#+ )(\S.*)$")),
}
NEW_PARAGRAPH = re.compile(r"(?:[-*>|]|\d+\.|```)(?:\s|$)|```")


def run(*command, folder):
    return subprocess.run(command, cwd=folder, capture_output=True, text=True, check=True).stdout


def renamed(text, names):
    for old, new in names:
        text = re.sub(old, new, text)
    return text


def wrap_comments(text, pattern):
    """Wraps each paragraph of a comment so that it passes scripts/check-comment-wrap.py."""
    lines = text.splitlines()
    paragraphs = list(comment_wrap.comment_paragraphs(text, pattern))

    for paragraph in reversed(paragraphs):
        first, last = paragraph[0][0], paragraph[-1][0]
        if not list(comment_wrap.wrap_findings("\n".join(lines[first - 1 : last]), pattern)):
            continue

        _, indent, marker, words = next(comment_wrap.comment_lines(lines[first - 1], pattern))
        item = comment_wrap.LIST_ITEM.match(words)
        start = indent + marker + (item.group() if item else words[: len(words) - len(words.lstrip())])
        following = start.replace(item.group(), " " * len(item.group())) if item else start
        all_words = " ".join(word for _, _, line_words in paragraph for word in line_words)
        if item:
            all_words = all_words.removeprefix(item.group().strip()).lstrip()
        lines[first - 1 : last] = filled(all_words.split(), start, following)

    return "\n".join(lines) + "\n"


def filled(words, start, following):
    """Puts as many words on each line as fit."""
    lines = [start + words[0]]

    for word in words[1:]:
        if len(lines[-1]) + 1 + len(word) <= WIDTH:
            lines[-1] += f" {word}"
        else:
            lines.append(following + word)

    return lines


def move_words_down(old_lines, lines, pattern):
    """If a line is now too long, this function moves its last words to the next line of the paragraph."""
    result, moved, below, in_fence = [], "", "", False

    for old, line in zip(old_lines, lines):
        in_fence ^= line.lstrip().startswith("```")
        parts = None if in_fence else pattern.match(line)
        fitted = len(old) <= WIDTH
        if moved and parts and not NEW_PARAGRAPH.match(parts[3]) and parts[1] + parts[2] == below:
            # This line continues the paragraph, so the moved words join it.
            line = f"{below}{moved} {parts[3]}"
            parts = pattern.match(line)
        elif moved:
            result.append(below + moved)

        moved = ""
        if fitted and parts and len(line) > WIDTH:
            item = comment_wrap.LIST_ITEM.match(parts[3])
            below = parts[1] + parts[2] + " " * (len(item.group()) if item else 0)
            cut = line.rfind(" ", len(below), WIDTH + 1)
            if cut > 0:
                line, moved = line[:cut], line[cut + 1 :]
        result.append(line)

    return result + ([below + moved] if moved else [])


def rename_text(name, text, names):
    """Returns the text of the file `name` with the new names."""
    new = renamed(text, names)
    if new == text:
        return text

    pattern = comment_wrap.comment_pattern(name)
    if pattern:
        return wrap_comments(new, pattern)
    prose = PROSE_IN.get(Path(name).suffix)
    if prose:
        return "\n".join(move_words_down(text.split("\n"), new.split("\n"), prose))
    return new


def names_from(folder, *command):
    """Returns the names of files that a git command prints with `-z`."""
    return [name for name in run("git", *command, folder=folder).split("\0") if name]


def remove_empty_folders(moved):
    """After the script renames the file `moved`, this function deletes the old folders that are now empty.

    If an empty folder stayed, cargo would look for a crate in it and fail.
    """
    for parent in moved.parents:
        if any(parent.iterdir()):
            return
        parent.rmdir()


def rename_all(folder, what, paths):
    """Changes the name in every file that git tracks in `folder`, and then stages the changes."""
    names = NAMES[what]
    paths = paths or ["."]
    # `-I` skips pictures and other binary files.
    for name in names_from(folder, "grep", "-IlzE", "-e", "[Dd]ispatch", "--", *paths, *SKIPPED):
        file = folder / name
        text = file.read_bytes().decode()
        file.write_bytes(rename_text(name, text, names).encode())

    for name in names_from(folder, "ls-files", "-z", "--", *paths, *SKIPPED):
        new = folder / renamed(name, names)
        if new != folder / name:
            new.parent.mkdir(parents=True, exist_ok=True)
            run("git", "mv", name, new, folder=folder)
            remove_empty_folders(folder / name)

    if (folder / "Cargo.toml").is_file():
        # This command makes cargo sort the names in Cargo.lock again, but it keeps
        # the same versions.
        run("cargo", "metadata", "--format-version=1", folder=folder)
        run("cargo", "fmt", folder=folder)
    run("git", "add", "--update", folder=folder)


def left_behind(names):
    """Returns the files that git does not track in the folders that get a new name."""
    others = names_from(Path(), "ls-files", "-z", "--others", "--directory")
    return [name for name in others if renamed(str(Path(name).parent), names) != str(Path(name).parent)]


def difference_from(new, what, paths, base, *options):
    """Changes the name in a copy of `base`, and returns the differences between that copy and `new`.

    Your own files stay as they are.
    """
    # The copy has a HEAD of its own. If `new` is HEAD, the script has to look up the
    # commit before it makes the copy.
    new = run("git", "rev-parse", "--verify", f"{new}^{{tree}}", folder=".").strip()
    with tempfile.TemporaryDirectory() as parent:
        copy = Path(parent) / "copy"
        run("git", "worktree", "add", "--quiet", "--detach", copy, base, folder=".")
        try:
            rename_all(copy, what, paths)
            return run("git", "diff", "--cached", *options, new, folder=copy)
        finally:
            run("git", "worktree", "remove", "--force", copy, folder=".")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("what", choices=NAMES, help="the name to change")
    parser.add_argument("paths", nargs="*", help="change the name only in these files and folders")
    parser.add_argument("--check", nargs=2, metavar=("BASE", "NEW"), help="prove that NEW changes only the name")
    parser.add_argument(
        "--dry-run", action="store_true", help="show what the rename would change, but leave your files alone"
    )
    args = parser.parse_args()

    if args.dry_run:
        print(difference_from("HEAD", args.what, args.paths, "HEAD"))
        return 0

    if args.check:
        base, new = args.check
        # With `-R`, a `+` marks the lines of NEW.
        found = difference_from(new, args.what, args.paths, base, "-R")
        print(found or "The commit changes only the name.")
        return 1 if found else 0

    if run("git", "status", "--porcelain", "--untracked-files=no", folder="."):
        sys.exit("Commit your changes first. Then you can undo the rename with `git reset --hard`.")
    others = left_behind(NAMES[args.what])
    if others:
        sys.exit(
            "Git does not track these files, so they would stay in a folder with the old name:\n"
            + "\n".join(others)
            + "\nMove them to another folder, or delete them. Then run the script again."
        )
    rename_all(Path(), args.what, args.paths)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except subprocess.CalledProcessError as error:
        sys.exit(f"{error}\n{error.stderr}")
