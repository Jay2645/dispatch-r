#!/usr/bin/env python3
"""Copies the review brief from docs/process/review.md and fills in the blanks.

The script writes the brief to a file and prints a message for the reviewer. The
message holds the path of that file. Do not add anything to the message. A
reviewer should not hear about the work from its author. Run the script from
the repository root:

    python3 scripts/write-review-brief.py change --type "..." --comment-read REPORT --out FILE
    python3 scripts/write-review-brief.py file PATH --type "..." --out FILE
    python3 scripts/write-review-brief.py comments --out FILE

If an LLM agent works in this clone, the script adds "An AI agent did this work."
to the brief for a full review. See scripts/run-for-agents.sh for how the script
recognizes an agent.

GitHub (https://github.com/) and Gerrit (https://www.gerritcodereview.com/) have
review tools that show a change to a reviewer. This project also needs a brief
for each review, and this script writes the brief.
"""

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

GUIDE = "docs/process/review.md"
SEPARATE_TYPES = "scripts/separate-types.toml"
BY_A_PERSON = "a person made this change without an LLM"
OPENING = "You are reviewing work for the Dispatch-R project."


def git(*args, index=None):
    command = ["git", *args]
    env = {**os.environ, "GIT_INDEX_FILE": index} if index else None
    return subprocess.run(command, env=env, capture_output=True, text=True, check=True).stdout.strip()


def who_did_it():
    """If an LLM agent works in this clone, returns the sentence "An AI agent did this work."

    If a person works in this clone, returns an empty string.
    """
    script = Path(__file__).with_name("run-for-agents.sh")
    command = ["sh", script, "echo", " An AI agent did this work."]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.rstrip()


def copied_briefs():
    """Finds the two briefs in docs/process/review.md.

    The first brief is for a full review. The second brief is for a reviewer who reads only the comments and documents.
    """
    parts = Path(GUIDE).read_text(encoding="utf-8").split("Copy from here down.\n\n---\n")
    try:
        _, full, comments = parts
    except ValueError:
        sys.exit(f'{GUIDE} must have two briefs. Put the line "Copy from here down." before each one.')

    return full.split("\nThe brief ends here.")[0].strip().removesuffix("---").strip(), comments.strip()


def fill(brief, starts_with, value):
    """Looks in `brief` for the blank that opens with the words in `starts_with`, and fills the blank in."""
    blank = re.compile(r"\[" + r"\s+".join(map(re.escape, starts_with.split())) + r"[^\]]*\]")
    brief, count = blank.subn(lambda _: value, brief)
    if count != 1:
        sys.exit(f'{GUIDE} must have one blank that starts with "[{starts_with}"')

    return brief


def command(index, rest):
    return f"GIT_INDEX_FILE={index} git {rest}" if index else f"git {rest}"


def review_brief(args):
    brief = copied_briefs()[0]
    if args.review == "file":
        work = f"the file `{args.path}`."
        tree = "none. The work is a file that is never committed."
        comment_read = ""
        entries = ""
    else:
        base = git("rev-parse", args.base)
        staged = git("write-tree", index=args.index)
        work = f"`git diff {base} {staged}`"
        work += f", and the commit message in `{args.message}`." if args.message else "."
        tree = f"{staged}. To print this hash, run `{command(args.index, 'write-tree')}`. The change is compared with {base}."
        comment_read = "; ".join(args.comment_read)
        show_entries = f"diff {base} {staged} -- {SEPARATE_TYPES}"
        entries = f"To see the entries, run `git {show_entries}`." if git(*show_entries.split()) else ""

    work += who_did_it()
    texts = [Path(source).read_text(encoding="utf-8").strip() for source in args.source]
    sources = "".join(f"{text}\n" if text.startswith("- ") else f"- {text}\n" for text in texts)
    notes = "".join(f"- `{note}`\n" for note in args.note)
    terms = f"The private list of words to search for is `{args.private_terms}`." if args.private_terms else ""
    brief = fill(brief, "the files to review", work)
    brief = fill(brief, "the tree's hash", tree)
    brief = fill(brief, "one line, for example", args.type)
    brief = fill(brief, "the result of each comment read", comment_read)
    brief = fill(brief, "The git command that shows the entries", entries)
    brief = fill(brief, "the path of each private note", "")
    brief = fill(brief, "any further primary sources", "")
    brief = fill(brief, "If the owner keeps a private list", terms)
    brief = brief.replace("- \n- \n", notes + sources)
    unused = [] if entries else ["**Question every entry"]
    if args.review == "file":
        unused += ["**Comment read:**", "If the line above names a report"]
    brief = "\n\n".join(p for p in brief.split("\n\n") if not p.startswith(tuple(unused)))

    if args.review == "change" and args.after_third:
        report, reviewed, decision = args.after_third
        brief += (
            '\n\n**This is the check after the third round.** Follow "After the last round" above.'
            f" The third round's report is in `{report}`. That round reviewed the tree {reviewed}."
            f" The lead agent or the owner decided what to do about the open findings. Read the decision in the file `{decision}`."
            " If the owner made the decision, the file quotes the owner."
        )

    return brief


def comment_brief(args):
    brief = copied_briefs()[1]
    files = git("diff", "--cached", "--name-only", args.since, index=args.index).splitlines()
    code = [name for name in files if not name.endswith(".md")]
    documents = [name for name in files if name.endswith(".md")]
    if not files:
        sys.exit("No changes are staged. Stage your change with `git add`, then run this script again.")

    lines = command(args.index, f"diff --cached -U0 {args.since}") + " | grep -oE '^(\\+\\+\\+ .*|@@ .* @@)'"
    passages = command(args.index, f"diff --cached --word-diff -U5 {args.since} -- '*.md'")

    prefix = f"GIT_INDEX_FILE={args.index} " if args.index else ""
    brief = fill(brief, "what the first command prints", f"`{prefix}pre-commit run comments-only --hook-stage manual`")
    brief = fill(brief, "what the second command prints", f"`{lines}`")
    brief = fill(brief, "what the third command prints", f"`{passages}`")
    brief = fill(brief, "If no code changed", "")
    paragraphs = brief.split("\n\n")
    if not code:
        paragraphs = [
            p for p in paragraphs if not p.startswith(("These are the comments", "Each comment has the number"))
        ]

    if not documents:
        paragraphs = [p for p in paragraphs if not p.startswith("These are the changed passages")]

    tree = f"The tree is printed by `{command(args.index, 'write-tree')}`."
    return "\n\n".join([tree, *paragraphs])


def one_line(text):
    if "\n" in text.strip():
        raise argparse.ArgumentTypeError("Write one line that names the type of work. Do not describe your changes.")

    return text.strip()


def comment_read_result(value):
    """Takes the result from the last line of a report. Returns the result and the path of the report."""
    if value == BY_A_PERSON:
        return value

    if not os.path.isfile(value):
        raise argparse.ArgumentTypeError(f'Give the path of a report, or "{BY_A_PERSON}".')

    last_line = Path(value).read_text(encoding="utf-8").strip().rpartition("\n")[2]
    result = re.fullmatch(r"Comment read: ((every sentence passes|changes needed) \(tree [0-9a-f]{40}\))", last_line)
    if not result:
        raise argparse.ArgumentTypeError(
            f'The last line of {value} must be "Comment read: every sentence passes (tree HASH)"'
            ' or "Comment read: changes needed (tree HASH)", with nothing else on the line.'
        )

    return f"{result[1]}, with the report in `{Path(value).resolve()}`"


def arguments():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    reviews = parser.add_subparsers(dest="review", required=True)
    change = reviews.add_parser("change", help="a full review of the staged change")
    file = reviews.add_parser("file", help="a full review of a file that is never committed")
    comments = reviews.add_parser("comments", help="a review of only the wording in comments and documents")
    file.add_argument("path")
    change.add_argument(
        "--comment-read",
        required=True,
        type=comment_read_result,
        action="append",
        help="a file with the whole report of a comment read. If there were two comment reads, give this option"
        f' twice. If no LLM worked on the change, write "{BY_A_PERSON}"',
    )
    change.add_argument("--message", help="the file that holds the commit message")
    change.add_argument(
        "--base",
        default="HEAD",
        help="the commit that your change starts from. If you staged your change on top of another staged change, give the tree of that other change instead",
    )
    change.add_argument(
        "--after-third",
        nargs=3,
        metavar=("REPORT", "TREE", "DECISION"),
        help="use this option for the check after the third round. Give three values in this order: the report file"
        " from the third round, the tree that the third round reviewed, and the decision file. In the decision file,"
        " write what you decided about the open findings. If the owner made the decision, quote the owner",
    )
    comments.add_argument("--since", default="HEAD", help="judge only what changed since this tree")
    for review in (change, file):
        review.add_argument("--type", required=True, type=one_line, help='such as "a decision record on storage"')
        review.add_argument("--source", action="append", default=[], help="a file of further primary sources")
        review.add_argument("--note", action="append", default=[], help="a private note or plan that the work follows")
        review.add_argument("--private-terms", help="the private list of words to search for")

    for review in (change, comments):
        review.add_argument(
            "--index",
            help="if you staged your change on top of another staged change, the git index file that you used",
        )

    for review in (change, file, comments):
        review.add_argument("--out", required=True, help="where to write the brief")
        review.add_argument(
            "--dry-run", action="store_true", help="show the brief on the screen instead of saving it to a file"
        )

    return parser.parse_args()


def main():
    args = arguments()
    try:
        if args.review == "comments":
            brief, message = comment_brief(args), ""
        else:
            brief, message = review_brief(args), OPENING + " "
    except subprocess.CalledProcessError as error:
        sys.exit(error.stderr.strip())

    if args.dry_run:
        print(brief)
        return

    Path(args.out).write_text(brief + "\n", encoding="utf-8")
    print(
        f"{message}Your whole brief is the file {Path(args.out).resolve()}. Read it in full and follow it.", flush=True
    )
    print(
        "\nSend only the line above to the reviewer. Choose the reviewer's model yourself. If you don't choose one,"
        " the reviewer may run on the same model as you.",
        file=sys.stderr,
    )


if __name__ == "__main__":
    main()
