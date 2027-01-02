#!/usr/bin/env python3
"""Copies the review brief from docs/process/review.md and fills in the blanks.

The script writes the brief to a file and prints a message for the reviewer. The
message holds the path of that file. Do not add anything to the message. A
reviewer should not hear about the work from its author. Run the script from
the top folder of the clone that holds your change:

    python3 scripts/write-review-brief.py change --type "..." --comment-read REPORT --out FILE
    python3 scripts/write-review-brief.py file PATH --type "..." --out FILE
    python3 scripts/write-review-brief.py comments --message MESSAGE --description DESCRIPTION --out FILE

If the comment reader marked any sentences, add --comment-decisions and the path
of a decisions file to the command for the full review. The file holds each
marked sentence and the author's decision about it.
See "The comment read" in docs/process/review.md.

The comments brief holds each commit message and the description of the pull
request. Give --message once for each planned commit. If you have not written a
description, give --no-description in place of --description.

If an LLM agent works in this clone, the script adds "An AI agent did this work."
to the brief for a full review. An agent must also use the option --passages. Its
value is the path of a file, or the word "none". See
docs/process/llm-agents.md for how an agent makes that file. See scripts/run-for-agents.sh for how the script recognizes an
agent.

If the checks in scripts/run-checks.sh have not passed on the staged files, an
agent gets no brief for the change. For an agent, the script also runs the
commit hooks on each commit message. If a hook refuses a message, the script
stops. If a person asks before the checks have passed, the script writes the
brief and prints a note about the checks.

For an agent, the script also finds out how many rounds of review the change
needs, and prints the number. If one round is enough, the reviewer can read that
in the brief. scripts/find-shipping-files.py finds the files that need three
rounds.

If the change adds text to CODE_QUALITY.md or CONTRIBUTING.md, the brief asks the
reviewer whether a person who uses no LLM needs the new text.

GitHub (https://github.com/) and Gerrit (https://www.gerritcodereview.com/) have
review tools that show a change to a reviewer. This project also needs a brief
for each review, and this script writes the brief.
"""

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

GUIDE = "docs/process/review.md"
SEPARATE_TYPES = "scripts/separate-types.toml"
REJECTED_FINDINGS = "docs/process/rejected-findings.md"
RULES = "CONTRIBUTING.md"
PAGES_FOR_PEOPLE = ("CODE_QUALITY.md", RULES)
RULE_ABOUT_LLM_FILES = "LLM-specific instructions go in LLM-specific files"
ONE_ROUND = (
    "This change is only process work, because it changes only tools and pages for working on the project. Process work"
    " by an LLM agent gets one round of review (requirement PROJ-6)."
)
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


def advice_about_checks(index):
    """If every check passed on the staged files, returns an empty string. Otherwise, returns a message with the command to run."""
    script = Path(__file__).with_name("run-checks.sh")
    command = ["sh", script, "--has-passed", git("write-tree", index=index)]
    answer = subprocess.run(command, capture_output=True, text=True, check=False)
    if answer.returncode not in (0, 1):
        sys.exit(f"{answer.stdout}{answer.stderr}")

    return answer.stdout.strip()


def check_folder():
    """If someone runs the script outside the top folder of its own clone, the script exits."""
    clone = Path(__file__).resolve().parents[1]
    folder = Path.cwd().resolve()
    if folder != clone:
        sys.exit(
            f"You are in the folder {folder}. This script belongs to the clone in {clone}. Find the clone that holds your"
            " change. Run `python3 scripts/write-review-brief.py` in the top folder of that clone."
        )


def list_from(name, *options):
    """Runs another script in the folder `scripts`. Returns the list that the other script prints."""
    command = [sys.executable, Path(__file__).with_name(name), *options]
    answer = subprocess.run(command, capture_output=True, text=True, check=False)
    if answer.returncode != 0:
        sys.exit(
            f"{answer.stderr}\nscripts/{name} failed. If a Python package is missing, run"
            " `pip install -r tools/requirements-dev.txt`."
        )

    return answer.stdout.strip()


def rejected_findings(base):
    """Returns the findings that the project's owner rejected before.

    The function reads docs/process/rejected-findings.md from the commit or tree
    `base`. If a change adds an entry, the reviewer of that change does not get
    the entry.
    """
    if not git("ls-tree", "--name-only", base, REJECTED_FINDINGS):
        return ""

    _, heading, entries = f"{git('show', f'{base}:{REJECTED_FINDINGS}')}\n".partition("\n## The list\n")
    if not heading:
        sys.exit(f'{REJECTED_FINDINGS} must have the heading "## The list".')

    return entries.strip()


def question_about_readers(base, staged):
    """If the change adds text to a page for people, returns a question about the new text for the reviewer.

    The function quotes the rule about such pages from the staged version of CONTRIBUTING.md. If a change edits one of
    the pages and the rule is gone, the script exits.
    """
    # If a change only moves the line breaks of a paragraph, a word diff shows no new text. Without the options
    # --no-color and --no-ext-diff, a person's git settings can change what git prints.
    options = ("--no-color", "--no-ext-diff", "--word-diff=porcelain", "-U0")
    changes = git("diff", *options, base, staged, "--", *PAGES_FOR_PEOPLE).splitlines()
    if not changes:
        return ""

    paragraphs = re.split(r"\n(?=- |\n)", git("show", f"{staged}:{RULES}"))
    rule = next((p.strip() for p in paragraphs if RULE_ABOUT_LLM_FILES in " ".join(p.split())), None)
    if rule is None:
        sys.exit(
            f'{RULES} does not have the words "{RULE_ABOUT_LLM_FILES}". The review brief quotes the paragraph around them.'
            " If you reworded that rule, change RULE_ABOUT_LLM_FILES in scripts/write-review-brief.py too."
        )

    if not any(line.startswith("+") and not line.startswith("+++ ") for line in changes):
        return ""

    quote = "\n".join(f"> {line}" for line in rule.splitlines())
    return (
        f"\n\n**The readers of the new text.** This change adds text to a page for people. `{RULES}` has this rule:\n\n{quote}\n\n"
        f"To see the new text, run `git diff {base} {staged} -- {' '.join(PAGES_FOR_PEOPLE)}`. For each rule in the new text,"
        ' answer this question in your reply: "Would a person who uses no LLM need this?" If the answer is no, the rule'
        " belongs in a file for LLM agents. Some rules are only for agents and do not mention LLMs. Report each rule that is"
        " only for agents as a finding that matters."
    )


def files_that_need_three_rounds(args):
    return list_from("find-shipping-files.py", git("rev-parse", args.base), git("write-tree", index=args.index))


def advice_about_rounds(args):
    """Returns a message for an agent with the number of review rounds that the staged change needs."""
    files = files_that_need_three_rounds(args)
    if not files:
        return f"{ONE_ROUND} Use the strongest model that you may use."

    names = "\n".join(f"  {file}" for file in files.splitlines())
    return f"This change needs three rounds of review because of these files:\n{names}"


def commit_messages(args):
    if args.review == "comments":
        return args.message

    return [Path(args.message).read_text(encoding="utf-8")] if args.message else []


def check_message(message):
    """Runs the commit hooks on the text of a commit message. If a hook refuses the message, the script exits."""
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "message.txt"
        file.write_text(message, encoding="utf-8")
        command = ["pre-commit", "run", "--all-files", "--hook-stage", "commit-msg", "--commit-msg-filename", str(file)]
        checks = subprocess.run(command, capture_output=True, text=True, check=False)

    if checks.returncode != 0:
        summary = message.strip().partition("\n")[0]
        sys.exit(
            f'{checks.stdout}{checks.stderr}\nA check refused the commit message "{summary}". After you fix the message, run this script again.'
        )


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


def without_empty_parts(brief, args, entries, tests, new_types, rejected):
    """Removes each paragraph of the brief that is about an empty list or about an option that the author left out."""
    unused = []
    if not entries:
        unused.append("**Question every entry")
    if not tests:
        unused += ["**Tests that may be weaker now.**", "For each assertion on the list"]
    if not new_types:
        unused += ["**Types that may repeat another type.**", "Compare each type on the list"]
    if not rejected:
        unused += ["**Findings that the owner rejected before.**", "If the work has one of the problems on that list"]
    if not args.passages:
        unused.append("**Passages about the subject of the work:**")
    if args.review == "file":
        unused += ["**Comment read:**", "If the line above names a report"]

    return "\n\n".join(p for p in brief.split("\n\n") if not p.startswith(tuple(unused)))


def part_about_the_last_round(args):
    reviewed, decision = args.after_last_round
    reports = ", ".join(f"`{report}`" for report in args.report)
    return (
        '\n\n**This is the check after the last round.** Follow "After the last round" above.'
        f" These are the reports of all the rounds, with the oldest first: {reports}. The newest report is about the"
        f" tree {reviewed}."
        f" The lead agent or the owner decided what to do about the open findings. Read the decision in the file `{decision}`."
        " If the owner made the decision, the file quotes the owner."
    )


def review_brief(args):
    by_agent = who_did_it()
    if by_agent and not args.passages:
        sys.exit(
            "Search the project's Markdown files for passages about the subject of your work. Write a list of them in a file."
            " Then add the option --passages and the path of the file. If you find no such passage, write the word"
            ' "none" instead of the path.'
        )

    brief = copied_briefs()[0]
    base = git("rev-parse", "HEAD" if args.review == "file" else args.base)
    rejected = rejected_findings(base)
    if args.review == "file":
        work = f"the file `{args.path}`."
        tree = "none. The work is a file that is never committed."
        comment_read = ""
        entries = ""
        tests = ""
        new_types = ""
        readers = ""
    else:
        staged = git("write-tree", index=args.index)
        work = f"`git diff {base} {staged}`"
        work += f", and the commit message in `{args.message}`." if args.message else "."
        tree = f"{staged}. To print this hash, run `{command(args.index, 'write-tree')}`. The change is compared with {base}."
        check_decisions([quote for _, quotes in args.comment_read for quote in quotes], args.comment_decisions)
        comment_read = "; ".join(result for result, _ in args.comment_read)
        show_entries = f"diff {base} {staged} -- {SEPARATE_TYPES}"
        entries = f"To see the entries, run `git {show_entries}`." if git(*show_entries.split()) else ""
        tests = list_from("changed-assertions.py", base, "--with", staged)
        new_types = list_from("check-repeated-names.py", "--new-types", base, staged)
        one_round = by_agent and not files_that_need_three_rounds(args)
        readers = (f" {ONE_ROUND}" if one_round else "") + question_about_readers(base, staged)

    work += f" Run every command from the folder `{Path.cwd()}`."
    work += by_agent + readers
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
    brief = fill(brief, "the new types", f"\n\n{new_types}")
    brief = fill(brief, "the rejected findings", f"\n\n{rejected}")
    # Fill in the list of weaker tests and the list of passages last. Both lists can quote a blank from
    # docs/process/review.md, and a later step would then fill in the quoted blank.
    brief = fill(brief, "the changed assertions and the new skipped tests", f"\n\n{tests}")
    brief = fill(brief, "the passages that the author found", args.passages or "")
    brief = brief.replace("- \n- \n", notes + sources)
    brief = without_empty_parts(brief, args, entries, tests, new_types, rejected)

    if args.review == "change" and args.after_last_round:
        brief += part_about_the_last_round(args)

    return brief


def commit_messages_and_description(args):
    """Returns the commit messages and the description. Each text has its own heading."""
    if not args.message:
        sys.exit("Save the message of each planned commit in a file. Then add --message and the path of each file.")

    if args.description is None and not args.no_description:
        sys.exit(
            "Save the description of the pull request in a file. Then add --description and the path of the file."
            " If you have not written a description, add --no-description."
        )

    texts = [("Commit message", text) for text in args.message]
    if args.description:
        texts.append(("Description of the pull request", args.description))

    # A commit message or a description can hold a block that opens with three backticks. We put tildes around
    # each text to keep such a block whole.
    return "\n\n".join(f"{heading}:\n\n~~~~text\n{text}\n~~~~" for heading, text in texts)


def comment_brief(args):
    texts = commit_messages_and_description(args)
    brief = copied_briefs()[1]
    since = args.since or "HEAD"
    files = git("diff", "--cached", "--name-only", since, index=args.index).splitlines()
    code = [name for name in files if not name.endswith(".md")]
    documents = [name for name in files if name.endswith(".md")]
    # If you rebuilt only a commit message, add --since to have the message read again.
    if not files and not args.since:
        sys.exit(
            "No changes are staged. Stage your change with `git add`, then run this script again."
            " If you rebuilt only a commit message or the description, add --since and the tree that the first"
            " reader read."
        )

    lines = command(args.index, f"diff --cached -U0 {since}") + " | grep -oE '^(\\+\\+\\+ .*|@@ .* @@)'"
    passages = command(args.index, f"diff --cached --word-diff -U5 {since} -- '*.md'")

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
    tree += f" Run every command from the folder `{Path.cwd()}`."
    # Fill in the commit messages and the description last. They can quote a blank from docs/process/review.md.
    return fill("\n\n".join([tree, *paragraphs]), "the commit messages and the description", texts)


def quoted_blocks(lines):
    """Yields a pair for each block of lines that start with `>`.

    The pair holds the text of the block and the index of the line after the block.
    A line that holds only `>` ends a block. The function puts one space between words. If the report and the
    decisions file break a quoted sentence in different places, the two quotes still match.
    """
    words = []
    for index, line in enumerate([*lines, ""]):
        quoted = line.lstrip().removeprefix(">").split() if line.lstrip().startswith(">") else []
        if quoted:
            words += quoted
        elif words:
            yield " ".join(words), index
            words = []


def check_decisions(quotes, decisions):
    """If the decisions file has no `Decision:` line under a quoted sentence, the script exits."""
    if not quotes:
        return

    if decisions is None:
        sys.exit(
            "The comment reader marked some sentences. Write a file that quotes each of them. Under each quote, write a line"
            ' that starts with "Decision:". Then add --comment-decisions and the path of the file.'
        )

    lines = decisions.split("\n")
    decided = set()
    for quote, after in quoted_blocks(lines):
        following = next((line for line in lines[after:] if line.strip() not in ("", ">")), "")
        if following.startswith("Decision:") and following.removeprefix("Decision:").strip():
            decided.add(quote)

    missing = [quote for quote in quotes if quote not in decided]
    if missing:
        sys.exit(
            'These quoted sentences have no "Decision:" line under them in the decisions file:\n'
            + "\n".join(f"> {quote}" for quote in missing)
        )


def one_line(text):
    if "\n" in text.strip():
        raise argparse.ArgumentTypeError("Write one line that names the type of work. Do not describe your changes.")

    return text.strip()


def list_of_passages(value):
    if value == "none":
        return value

    if not os.path.isfile(value):
        raise argparse.ArgumentTypeError('Give the word "none", or the path of a file that lists the passages.')

    passages = Path(value).read_text(encoding="utf-8").strip()
    if not passages:
        raise argparse.ArgumentTypeError(f'{value} is empty. If you found no passage, write the word "none".')

    return f"\n\n{passages}"


def existing_file(value):
    if not os.path.isfile(value):
        raise argparse.ArgumentTypeError(f"{value} is not a file.")

    return value


def text_of_file(value):
    text = Path(existing_file(value)).read_text(encoding="utf-8").strip()
    if not text:
        raise argparse.ArgumentTypeError(f"{value} is empty.")

    return text


def comment_read_result(value):
    """Takes the result from the last line of a report.

    Returns a line that holds the result and the path of the report. Also returns the sentences that the report quotes.
    """
    if value == BY_A_PERSON:
        return value, []

    if not os.path.isfile(value):
        raise argparse.ArgumentTypeError(f'Give the path of a report, or "{BY_A_PERSON}".')

    report = Path(value).read_text(encoding="utf-8").strip()
    last_line = report.rpartition("\n")[2]
    result = re.fullmatch(r"Comment read: ((every sentence passes|changes needed) \(tree [0-9a-f]{40}\))", last_line)
    if not result:
        raise argparse.ArgumentTypeError(
            f'The last line of {value} must be "Comment read: every sentence passes (tree HASH)"'
            ' or "Comment read: changes needed (tree HASH)", with nothing else on the line.'
        )

    quotes = [quote for quote, _ in quoted_blocks(report.split("\n"))]
    if result[2] == "changes needed" and not quotes:
        raise argparse.ArgumentTypeError(
            f"The report in {value} asks for changes and quotes no sentence. The reader has to quote each marked sentence on"
            ' lines that start with "> ". Run the comment read again with a new reader.'
        )

    return f"{result[1]}, with the report in `{Path(value).resolve()}`", quotes


def arguments():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    reviews = parser.add_subparsers(dest="review", required=True)
    change = reviews.add_parser("change", help="a full review of the staged change")
    file = reviews.add_parser("file", help="a full review of a file that is never committed")
    comments = reviews.add_parser("comments", help="a review of only the wording in comments and documents")
    file.add_argument("path", type=existing_file)
    change.add_argument(
        "--comment-read",
        required=True,
        type=comment_read_result,
        action="append",
        help="a file with the whole report of a comment read. If there were two comment reads, give this option"
        f' twice. If no LLM worked on the change, write "{BY_A_PERSON}"',
    )
    change.add_argument(
        "--comment-decisions",
        type=text_of_file,
        help="a file that quotes each sentence that a comment read marked. Write a line that starts with"
        ' "Decision:" under each quote. On that line, say what you did with the sentence, and give your reason. The'
        " full reviewer does not get the file",
    )
    change.add_argument("--message", type=existing_file, help="the file that holds the commit message")
    change.add_argument(
        "--base",
        default="HEAD",
        help="the commit that your change starts from. If you staged your change on top of another staged change, give the tree of that other change instead",
    )
    change.add_argument(
        "--after-last-round",
        nargs=2,
        metavar=("TREE", "DECISION"),
        help="use this option for the check after the last round. Give two values in this order: the tree that the last"
        " reviewer read, and the decision file. In the decision file, write what you decided about the open findings."
        " If the owner made the decision, quote the owner",
    )
    change.add_argument(
        "--report",
        type=existing_file,
        action="append",
        help="a file with the whole reply of an earlier reviewer. With --after-last-round, give this option once for"
        " each round, and start with the first round",
    )
    comments.add_argument("--since", help="judge only what changed in the files since this tree")
    comments.add_argument(
        "--message",
        type=text_of_file,
        action="append",
        help="a file that holds the message of a planned commit. Give this option once for each commit",
    )
    description = comments.add_mutually_exclusive_group()
    description.add_argument(
        "--description", type=text_of_file, help="the file that holds the description of the pull request"
    )
    description.add_argument("--no-description", action="store_true", help="you have not written a description")
    for review in (change, file):
        review.add_argument("--type", required=True, type=one_line, help='such as "a decision record on storage"')
        review.add_argument(
            "--passages",
            type=list_of_passages,
            help='the word "none", or the path of a file that lists the passages about the subject of your work.'
            " If an LLM agent works in this clone, the script needs this option",
        )
        review.add_argument(
            "--source", type=existing_file, action="append", default=[], help="a file of further primary sources"
        )
        review.add_argument(
            "--note",
            type=existing_file,
            action="append",
            default=[],
            help="a private note or plan that the work follows",
        )
        review.add_argument("--private-terms", type=existing_file, help="the private list of words to search for")

    for review in (change, comments):
        review.add_argument(
            "--index",
            type=existing_file,
            help="if you staged your change on top of another staged change, the git index file that you used",
        )

    for review in (change, file, comments):
        review.add_argument("--out", required=True, help="where to write the brief")
        review.add_argument(
            "--dry-run", action="store_true", help="show the brief on the screen instead of saving it to a file"
        )

    args = parser.parse_args()
    if args.review == "change" and bool(args.after_last_round) != bool(args.report):
        parser.error("Use --after-last-round and --report together.")

    if args.review == "change" and args.after_last_round:
        decision = args.after_last_round[1]
        if not os.path.isfile(decision):
            parser.error(f"argument --after-last-round: {decision} is not a file.")

    return args


def main():
    args = arguments()
    check_folder()
    try:
        if args.review == "comments":
            brief, message = comment_brief(args), ""
        else:
            brief, message = review_brief(args), OPENING + " "

        advice = "" if args.review == "file" else advice_about_checks(args.index)
        if advice and who_did_it():
            sys.exit(advice)

        if args.review != "file" and who_did_it():
            for text in commit_messages(args):
                check_message(text)
    except subprocess.CalledProcessError as error:
        sys.exit(error.stderr.strip())
    except FileNotFoundError as error:
        sys.exit(f"{error.filename} was not found.")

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
    if args.review == "change" and not args.after_last_round and who_did_it():
        print(f"\n{advice_about_rounds(args)}", file=sys.stderr)

    if advice:
        print(f"\n{advice}", file=sys.stderr)


if __name__ == "__main__":
    main()
