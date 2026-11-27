"""Refuse a commit or push whose contents no reviewer has passed.

Every change is reviewed before it is committed (CONTRIBUTING.md, "How a
change gets in"). This script makes that hard to skip by accident. A reviewer
briefed as docs/process/review.md says ends its report with a line such as

    Review verdict: nothing needs changing (tree <hash>)

("only minor findings", "judgment call recorded" or "owner approved as it
stands" also pass), where <hash> is the staged tree it reviewed
(`git write-tree`). When the reviewer stops, a Claude Code hook
(.claude/settings.json) reads that line from the reviewer's own transcript
and leaves a record. The pre-commit framework's pre-commit and pre-push hooks
(.pre-commit-config.yaml) then refuse anything whose tree has no record.

A second Claude Code hook, the guard, refuses a tool call that would switch
those hooks off: `--no-verify` or `-n` on a commit or push; `SKIP=` naming a
gate hook; a GIT_CONFIG_* or PRE_COMMIT_ALLOW_NO_CONFIG setting, or a
`git -c core.hooksPath`, on a commit or push; `pre-commit uninstall`; any
change to core.hooksPath; and writing to git's hooks folder, .git/config or
the review records, by a shell command or by Write, Edit or NotebookEdit.
A Write or Edit that leaves .pre-commit-config.yaml without the gate's two
hooks is refused too; a shell command that edits that file is not judged.

The commit check runs only where git runs its pre-commit hook: `git commit`.
`git merge`, `git cherry-pick` and `git rebase` make commits without it, so
the push check catches those. It looks at every local commit on a branch or
a tag, or at a detached HEAD, that no remote has, not only the refs being
pushed, since pre-commit names only the first of them; so one unreviewed
commit on any local branch holds back every push until it is reviewed.

    review-gate check-commit
    review-gate check-push
    review-gate record [--dry-run] --repo PATH < (SubagentStop hook input)
    review-gate guard [--only-mentioning TEXT] < (PreToolUse hook input)

Every hook runs the committed copy of this file, never the working copy,
through scripts/run-review-gate.sh and the command form its opening comment
gives; that is why this script also runs when given to `python3 -c`.
The git hooks are installed with
`pre-commit install --hook-type pre-commit --hook-type pre-push`. Records live
in review-records/ in git's common folder, which every worktree of the
repository shares, outside the repository's files.

Why a gate of our own: GitHub's branch protection, Gerrit's review labels and
git-appraise all record a review on a server or in git notes, after the change
has been committed and sent. None of them can stop an agent from committing an
unreviewed tree on its own machine, which is the one thing this gate is for. A
person's change is reviewed through a pull request, with branch protection on
main, instead.

Why the guard is a hook and not Claude Code's own `permissions.deny` rules:
a Bash rule matches a command by its prefix, and the ways to skip a hook do
not sit at a fixed prefix: options in any order (`git commit -m x
--no-verify`), bundled short options (`-anm`), a `git -c` setting or a
GIT_CONFIG_* variable before the command, or a second command after `;`.
Path rules such as `Edit(**/.git/hooks/**)` could take over the check on
Write, Edit and NotebookEdit, but a project's rules do not reach a session
started elsewhere that works on this repository, which is what
`--only-mentioning` is for, so that check stays here beside the rest.

The guard reads a shell command the way a person writes one. It stops
accidents, not someone set on getting round it.
"""

import argparse
import json
import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

# The verdicts that let a change through. "Only minor findings" lists them
# for the owner without holding the change. The last two come after the
# third round: "judgment call recorded" from a reviewer who checked that the
# lead's written call answers every open finding for exactly this tree, and
# "owner approved as it stands" from a reviewer given the owner's own words.
VERDICT = re.compile(
    r"^Review verdict: (?:nothing needs changing|only minor findings|judgment call recorded|owner approved as it stands)"
    r" \(tree ([0-9a-f]{40})\)\s*$",
    re.MULTILINE,
)
# The fixed opening sentence of the brief in docs/process/review.md, which
# marks a subagent as a reviewer.
BRIEF_OPENING = "You are reviewing work for the Dispatch-R project"
ZERO = "0" * 40

# What the guard protects: git's hooks, the review records, the setting that
# moves the hooks somewhere else, and the file that setting can be written to.
PROTECTED = re.compile(
    r"(^|/)\.git/hooks(/|$)|(^|/)review-records(/|$)|core\.hookspath|(^|/)\.git/config$", re.IGNORECASE
)
# The pre-commit framework's config, and the hooks in it that run the gate.
PRE_COMMIT_CONFIG = ".pre-commit-config.yaml"
GATE_HOOK_IDS = ("review-gate-commit", "review-gate-push")
# Commands that only read what they are given, so naming a protected path to
# them is harmless. A redirection is judged on its own.
READERS = {"cat", "less", "more", "head", "tail", "grep", "egrep", "fgrep", "rg", "ls", "stat", "file", "wc", "diff"}
READERS |= {"echo", "printf", "realpath", "readlink", "test", "["}
GIT_READERS = {"log", "show", "diff", "grep", "status", "blame", "ls-files", "rev-parse"}
GIT_CONFIG_READS = {"--get", "--get-all", "--get-regexp", "-l", "--list", "get", "list"}
# git's options before the subcommand that take the next word as their value.
GIT_VALUE_OPTIONS = {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env"}
# Options of `git commit` whose value follows them; the value is never an option.
COMMIT_VALUE_OPTIONS = {"-m", "-F", "-C", "-c", "-t", "--message", "--file", "--author", "--date", "--template"}
COMMIT_VALUE_LETTERS = "mFCct"
# The characters shlex splits off as operators; a line break ends a command
# as ";" does.
OPERATOR_CHARS = ";&|()<>\n"
# git reads settings from the GIT_CONFIG variables too, so any of them can
# move core.hooksPath for one command; PRE_COMMIT_ALLOW_NO_CONFIG lets a
# commit through when the framework's config is missing.
HOOK_OVERRIDE = re.compile(r"GIT_CONFIG(_[A-Z0-9_]+)?=|PRE_COMMIT_ALLOW_NO_CONFIG=")
ASSIGNMENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*=.*")
# Commands that run the command after them (and their own options).
PREFIX_COMMANDS = {"env", "nice", "ionice", "time", "timeout", "command", "sudo", "nohup", "exec", "stdbuf", "xargs"}


def git(*args, cwd=None):
    out = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True)
    return out.stdout.strip()


def object_type(name, cwd=None):
    """What kind of git object a name is ("tree", "commit", ...), or "" if there is none."""
    out = subprocess.run(["git", "cat-file", "-t", name], cwd=cwd, capture_output=True, text=True, check=False)
    return out.stdout.strip() if out.returncode == 0 else ""


def records_dir(cwd=None):
    common = git("rev-parse", "--path-format=absolute", "--git-common-dir", cwd=cwd)
    return Path(common) / "review-records"


def has_record(tree, cwd=None):
    return (records_dir(cwd) / tree).is_file()


def check_commit():
    tree = git("write-tree")
    if has_record(tree):
        return 0
    print(f"review-gate: the staged changes (tree {tree}) have not passed review.", file=sys.stderr)
    print("review-gate: have them reviewed first (docs/process/review.md).", file=sys.stderr)
    return 1


def commits_to_push(environ):
    """Every local commit that no remote has yet, whichever refs this push names.

    pre-commit's pre-push hook names only the first ref with new commits
    (`git push origin main feature`, `--all` and `--follow-tags` push more), so
    every branch and tag is checked, and HEAD for a detached checkout.
    """
    tips = ["--branches", "--tags", "HEAD"]
    # A push of a commit no branch holds (`git push origin SHA:refs/heads/x`).
    tips += [environ["PRE_COMMIT_TO_REF"]] if environ.get("PRE_COMMIT_TO_REF") else []
    remote_tip = environ.get("PRE_COMMIT_FROM_REF", ZERO)
    # The remote's tip may never have been fetched; --remotes still bounds the list.
    exclude = [f"^{remote_tip}"] if object_type(remote_tip) == "commit" else []
    return git("rev-list", *tips, *exclude, "--not", "--remotes").split()


def check_push(environ):
    unreviewed = [c for c in commits_to_push(environ) if not has_record(git("rev-parse", f"{c}^{{tree}}"))]
    if not unreviewed:
        return 0
    remote = environ.get("PRE_COMMIT_REMOTE_NAME", "the remote")
    for commit in unreviewed:
        summary = git("log", "-1", "--format=%h %s", commit)
        print(f"review-gate: {summary} has not passed review; not pushing it to {remote}.", file=sys.stderr)
    return 1


def transcript_entries(path):
    """The transcript's entries. A line that is not a JSON object is skipped."""
    entries = []
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        try:
            entry = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(entry, dict):
            entries.append(entry)
    return entries


def blocks(entry):
    """The content blocks of one transcript entry; plain text becomes one text block."""
    message = entry.get("message")
    content = message.get("content") if isinstance(message, dict) else None
    if isinstance(content, str):
        return [{"type": "text", "text": content}]
    if not isinstance(content, list):
        return []
    return [block for block in content if isinstance(block, dict)]


def block_texts(block):
    """The text a block holds: its text, or the string inputs of a tool call."""
    if block.get("type") == "text" and isinstance(block.get("text"), str):
        return [block["text"]]
    inputs = block.get("input")
    if block.get("type") != "tool_use" or not isinstance(inputs, dict):
        return []
    return [value for value in inputs.values() if isinstance(value, str)]


def texts(entries, kind):
    """Every piece of text in the entries of one kind ("user" or "assistant"), in order."""
    return [text for entry in entries if entry.get("type") == kind for b in blocks(entry) for text in block_texts(b)]


def first_prompt(entries):
    """The text of the first message the subagent was given, with its spacing evened out."""
    first_user = next((entry for entry in entries if entry.get("type") == "user"), {})
    return " ".join(" ".join(texts([first_user], "user")).split())


def last_words(entries):
    """The last piece of text the subagent wrote: a reply, or what it handed to a tool."""
    written = texts(entries, "assistant")
    return written[-1] if written else ""


def record(event, repo, dry_run=False):
    path = event.get("agent_transcript_path")
    if not path or not Path(path).is_file():
        return 0
    entries = transcript_entries(path)
    if BRIEF_OPENING not in first_prompt(entries):
        return 0
    found = VERDICT.findall(last_words(entries))
    if not found or object_type(found[-1], cwd=repo) != "tree":
        return 0
    tree = found[-1]
    if dry_run:
        print(f"review-gate: would record a passing review of tree {tree[:12]}")
        return 0
    target = records_dir(repo)
    target.mkdir(exist_ok=True)
    (target / tree).write_text(json.dumps({"agent": event.get("agent_id"), "transcript": path}) + "\n")
    print(json.dumps({"systemMessage": f"review-gate: recorded a passing review of tree {tree[:12]}"}))
    return 0


def segments(command):
    """Each simple command as (its words, the files it redirects output to), or None if unreadable."""
    lexer = shlex.shlex(command, posix=True, punctuation_chars=OPERATOR_CHARS)
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    try:
        tokens = list(lexer)
    except ValueError:
        return None
    found, words, writes = [], [], []
    for token, previous in zip(tokens, ["", *tokens], strict=False):
        is_operator = set(token) <= set(OPERATOR_CHARS)
        if ">" in previous and set(previous) <= set(OPERATOR_CHARS):
            writes.append(token)
        elif not is_operator:
            words.append(token)
        elif "<" not in token and ">" not in token:
            found.append((words, writes))
            words, writes = [], []
    found.append((words, writes))
    return found


def git_subcommand(words):
    """git's subcommand and the words after it, or ("", []) for anything that is not git."""
    if not words or Path(words[0]).name != "git":
        return "", []
    index = 1
    while index < len(words) and words[index].startswith("-"):
        index += 2 if words[index] in GIT_VALUE_OPTIONS else 1
    if index >= len(words):
        return "", []
    return words[index], words[index + 1 :]


def command_words(words):
    """The words of the command a segment runs, past `NAME=value` settings and prefixes such as env or sudo."""
    index = 0
    while index < len(words) and ASSIGNMENT.fullmatch(words[index]):
        index += 1
    words = words[index:]
    if not words or Path(words[0]).name not in PREFIX_COMMANDS:
        return words
    # A prefix's own options vary (`nice -n 5`, `sudo -u name`), so git is found by name.
    git_at = next((i for i, word in enumerate(words) if Path(word).name == "git"), None)
    return words[git_at:] if git_at is not None else command_words(words[1:])


def without_messages(command):
    """A command's words without the values of `git commit`'s message options, which are prose."""
    subcommand, rest = git_subcommand(command)
    if subcommand != "commit":
        return command
    kept = command[: len(command) - len(rest)]
    for word, previous in zip(rest, ["", *rest], strict=False):
        if previous in COMMIT_VALUE_OPTIONS or word.startswith(("--message=", "--file=")):
            continue
        kept.append(word)
    return kept


def only_reads(command):
    """Whether a command only reads the files and settings it names."""
    if not command:
        return True
    subcommand, rest = git_subcommand(command)
    if subcommand == "config":
        # A lone setting name, as in `git config core.hooksPath`, prints its value.
        return any(word in GIT_CONFIG_READS for word in rest) or (len(rest) == 1 and not rest[0].startswith("-"))
    if subcommand:
        return subcommand in GIT_READERS
    return Path(command[0]).name in READERS


def skips_hooks(subcommand, rest):
    """Whether `git commit` or `git push` is told to skip its hooks."""
    if subcommand not in ("commit", "push"):
        return False
    for word, previous in zip(rest, ["", *rest], strict=False):
        if word == "--":
            return False
        if subcommand == "commit" and previous in COMMIT_VALUE_OPTIONS:
            continue
        # git takes any unambiguous start of a long option, down to --no-v.
        if len(word) >= len("--no-v") and "--no-verify".startswith(word):
            return True
        if subcommand == "commit" and short_options_skip_hooks(word):
            return True
    return False


def short_options_skip_hooks(word):
    """True for `-n` in a bundle of short options such as `-an`, before any that takes a value."""
    if not re.fullmatch(r"-[A-Za-z]+", word):
        return False
    before_value = re.split(f"[{COMMIT_VALUE_LETTERS}]", word[1:])[0]
    return "n" in before_value


def shell_argument(command):
    """The command string handed to `sh -c`, `bash -c` or `eval`, if any."""
    if command[:1] == ["eval"]:
        return " ".join(command[1:])
    if command[1:2] != ["-c"] or Path(command[0]).name not in ("sh", "bash", "dash", "zsh"):
        return None
    return command[2] if command[2:] else None


def refusal(words, writes):
    """Why one simple command must not run, or None."""
    if any(PROTECTED.search(target) for target in writes):
        return "writes to git's hooks or the review records"
    if any(word.startswith("SKIP=") and "review-gate" in word for word in words):
        return "skips the review gate's hooks"
    command = command_words(words)
    if command[:2] == ["pre-commit", "uninstall"]:
        return "removes git's hooks"
    if any(PROTECTED.search(word) for word in without_messages(command)) and not only_reads(command):
        return "changes git's hooks, the review records or core.hooksPath"
    if skips_hooks(*git_subcommand(command)):
        return "skips git's hooks"
    nested = shell_argument(command)
    return guard_command(nested) if nested else None


def guard_command(command):
    """Why a shell command must not run, or None."""
    parsed = segments(command)
    if parsed is None:
        # The shell may still read what shlex cannot, such as a here-document
        # holding an apostrophe, so anything that names the gate's parts is refused.
        words = command.split()
        mentions = any(PROTECTED.search(word) for word in words) or "--no-v" in command or "SKIP=" in command
        mentions = mentions or "GIT_CONFIG" in command or "PRE_COMMIT_ALLOW_NO_CONFIG" in command
        return "cannot be read, and names a part of the review gate" if mentions else None
    if commits_or_pushes(parsed) and any(HOOK_OVERRIDE.match(word) for words, _ in parsed for word in words):
        return "changes git's or the hook framework's settings for a commit or push"
    return next((why for words, writes in parsed if (why := refusal(words, writes))), None)


def commits_or_pushes(parsed):
    return any(git_subcommand(command_words(words))[0] in ("commit", "push") for words, _ in parsed)


def deny(why):
    reason = f"review-gate: refused, because this {why}. Changes are reviewed before they are committed."
    decision = {"permissionDecision": "deny", "permissionDecisionReason": reason}
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", **decision}}))
    return 0


def guard(event, only_mentioning=None):
    tool_input = event.get("tool_input", {})
    if only_mentioning and only_mentioning not in json.dumps(tool_input) + event.get("cwd", ""):
        return 0
    for key in ("file_path", "notebook_path"):
        if PROTECTED.search(tool_input.get(key, "")):
            return deny("writes to git's hooks, its config or the review records")
    if drops_gate_hooks(tool_input):
        return deny("removes the review gate's hooks from .pre-commit-config.yaml")
    why = guard_command(tool_input.get("command", ""))
    return deny(why) if why else 0


def drops_gate_hooks(tool_input):
    """Whether a Write or Edit leaves .pre-commit-config.yaml without a hook that runs the gate."""
    if Path(tool_input.get("file_path", "")).name != PRE_COMMIT_CONFIG:
        return False
    if "content" in tool_input:
        return not all(hook in tool_input["content"] for hook in GATE_HOOK_IDS)
    old, new = tool_input.get("old_string", ""), tool_input.get("new_string", "")
    return any(hook in old and hook not in new for hook in GATE_HOOK_IDS)


def build_parser():
    parser = argparse.ArgumentParser(prog="review-gate", description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check-commit", help="refuse a staged tree with no passing review")
    commands.add_parser("check-push", help="refuse pushing a commit whose tree has no passing review")
    record_parser = commands.add_parser("record", help="record a reviewer's passing verdict (SubagentStop hook)")
    record_parser.add_argument("--repo", required=True, help="the repository whose records to write")
    record_parser.add_argument("--dry-run", action="store_true", help="say what would be recorded, write nothing")
    guard_parser = commands.add_parser("guard", help="refuse tool calls that would skip the gate (PreToolUse hook)")
    guard_parser.add_argument(
        "--only-mentioning", metavar="TEXT", help="judge only tool calls whose input or folder names TEXT"
    )
    return parser


def main(argv):
    args = build_parser().parse_args(argv[1:])
    if args.command == "check-commit":
        return check_commit()
    if args.command == "check-push":
        return check_push(os.environ)
    event = json.load(sys.stdin)
    if args.command == "record":
        return record(event, args.repo, args.dry_run)
    return guard(event, args.only_mentioning)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
