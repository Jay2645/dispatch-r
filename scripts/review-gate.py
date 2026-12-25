"""Refuse to commit or push a change that no reviewer has passed.

Every change is reviewed before it is committed (CONTRIBUTING.md, "Steps for
every change"). This script makes that hard to skip by accident. The brief for
reviewers is in docs/process/review.md. A report ends with a verdict line, for
example:

    Review verdict: nothing needs changing (tree <tree>, base <base>)

A verdict of "only minor findings", "judgment call recorded", or "owner approved
as it stands" also passes. <tree> is the hash that `git write-tree` prints for
the staged files. <base> is the full hash of the commit or tree that the
reviewed diff starts from.

Claude Code (https://claude.com/product/claude-code) runs a hook when the
reviewer stops. The hook finds the verdict in the transcript of the reviewer,
and records a fingerprint of the reviewed diff. The settings of the hook are in
.claude/settings.json. The hooks set up in .pre-commit-config.yaml look for that
record before each commit and each push. They compare a commit with its parent.
If no reviewer passed that diff, the hooks refuse the commit or the push. The
commit check compares the staged files with HEAD. If nothing is staged, the
check passes. During `git commit --amend`, HEAD is still the old commit. The
check then compares the staged files with the commit you want to change. To
change the last commit, run `git reset --soft HEAD~1` and commit again.

The gate records the change that was reviewed. Changes can be stacked. For
example, change B can be built on top of change A. When change A passes its
review, change A is committed, and change B is rebuilt on the new main. A
rebuild that copies whole files can undo a change that was merged earlier. The
diff shows the undone change. The hash of the tree would not show it. The
fingerprint comes from `git patch-id --verbatim`: the ID git uses to spot the
same change applied somewhere else. The ID leaves out line numbers and blob
hashes. It keeps every added line, removed line, and context line. Whitespace
counts too. If the patch and the lines around it stay the same, the patch can
move to a new base and keep its record. If an added or removed line, its
whitespace, or a file mode changes, the patch needs a new review.

If main changed a line near a reviewed patch, the fingerprint no longer matches.
The gate then looks for a reviewed patch that adds and removes the same lines as
the new patch. If the gate finds one, it runs `git merge-tree` to move the
reviewed patch to the new main. `git merge-tree` needs git 2.38 or later. If
every line of every file is the same in git's result and in the agent's version,
the change passes and gets a record of its own. If the agent put a line into the
wrong function, the two differ and the gate refuses the change. The gate does
not move a patch that edits a protected file (docs/process/protected-files.txt).
That patch needs a new review.

Claude Code can also run in the cloud, in a thread of a Claude project
(https://code.claude.com/docs/en/claude-projects). A cloud thread does not run
the hooks in this repository. There the reviewer uses `file-verdict` to record
its own verdict line. The recording hook needs the transcript of the reviewer on
disk, and a cloud thread does not save one there. The gate cannot tell who ran
`file-verdict`. For this reason, a record made by `file-verdict` is weaker than
a record made by the hook. The command works only in a cloud session. In a
session that runs the hooks, the guard refuses the command.

The guard is a second Claude Code hook. It protects the pre-commit and pre-push
hooks by refusing a tool call that does any of this:

- a commit with `-n`;
- a commit or push with `--no-verify`, `env -i`, `sudo`, or
  `git -c core.hooksPath`;
- a commit or push that sets a GIT_CONFIG_* variable,
  PRE_COMMIT_ALLOW_NO_CONFIG, or CLAUDE_CODE_CHILD_SESSION;
- a command that sets `SKIP=` to a value that names a gate hook or the
  change-size check;
- `pre-commit uninstall`;
- `file-verdict`;
- any change to core.hooksPath;
- a shell command, Write, Edit, or NotebookEdit that writes to git's hooks
  folder, .git/config, or the review records;
- an MCP tool whose name or input shows that it commits or pushes.

If a Write or Edit would leave .pre-commit-config.yaml without the gate's two
hooks, the guard refuses it too. The guard does not check a shell command that
edits that file.

If a change is over the size limit, only the owner lets it through. For this
reason, the guard protects the change-size check too.

The commit and push checks run only for Claude Code. Claude Code sets
CLAUDE_CODE_CHILD_SESSION=1 for the commands it runs, and
scripts/run-review-gate.sh looks for that variable. A person's commits and
pushes are not checked. Versions of Claude Code before v2.1.172 do not set that
variable, and the guard refuses their commits and pushes.

Of the git commands that make commits, only `git commit` sets off the commit
check. `git merge`, `git cherry-pick`, and `git rebase` skip it, so the push
check catches the commits they make. pre-commit names only the first ref being
pushed. For this reason, the push check looks at every commit that no remote
has. It looks on every local branch, on every tag, and on a detached HEAD. If
any local branch has an unreviewed commit, the check refuses every push until
that commit is reviewed.

    review-gate check-commit
    review-gate check-push
    review-gate record [--dry-run] --repo PATH < (SubagentStop hook input)
    review-gate file-verdict [--dry-run] "Review verdict: ..."
    review-gate guard [--only-mentioning TEXT] < (PreToolUse hook input)

Every hook runs the committed copy of this file. No hook runs the working copy.
The command for a hook is in the opening comment of scripts/run-review-gate.sh,
which passes this script to `python3 -c`. The git hooks are installed with
`pre-commit install --hook-type pre-commit --hook-type pre-push`. Records are
kept in git's common folder, under review-records/. All worktrees of the
repository share that folder, and git never commits what is in it.

Similar tools: GitHub (https://github.com/), Gerrit, and git-appraise can all
record a review, but only after the change is committed. None of them can stop
an agent from committing an unreviewed tree on its own machine. Stopping that is
the one thing this gate is for. A change sent in from outside is reviewed as a
pull request instead.

A `permissions.deny` rule in Claude Code matches the text of a command. Someone
can write that command another way, and the rule no longer matches it. For
example, they can run short options together (`-anm`) or put the command inside
`sh -c`. Path rules such as `Edit(**/.git/hooks/**)` could check Write, Edit,
and NotebookEdit. However, Claude Code loads those rules only in sessions that
start in this repository. With `--only-mentioning`, the guard also covers
sessions that start elsewhere. For this reason, the guard checks Write, Edit,
and NotebookEdit itself.

The guard recognizes shell commands in their usual forms. Recognizing the usual
forms is enough to catch accidents. Someone determined could still get round it.
"""

import argparse
import itertools
import json
import os
import re
import shlex
import subprocess
import sys
from pathlib import Path

# The verdicts that let a change through. "Only minor findings" lists them
# for the owner without holding the change. The last two come after the
# third round. "Judgment call recorded" is from a reviewer who checked that the
# lead's written call answers every open finding for exactly this change.
# "Owner approved as it stands" is from a reviewer who read what the owner wrote.
VERDICT = re.compile(
    r"Review verdict: (?:nothing needs changing|only minor findings|judgment call recorded|owner approved as it stands)"
    r" \(tree ([0-9a-f]{40}), base ([0-9a-f]{40})\)"
)
# The brief in docs/process/review.md always opens with this sentence. A
# transcript whose first message contains the sentence belongs to a reviewer.
BRIEF_OPENING = "You are reviewing work for the Dispatch-R project"
ZERO = "0" * 40
PROTECTED_FILES = "docs/process/protected-files.txt"
# Before version 2.45, `git merge-tree` works only on commits, so the gate makes a
# commit from each tree. Git needs a name and a date for every commit. If the gate
# makes a commit from the same tree twice, git stores only one commit.
SCRATCH_COMMIT = {
    f"GIT_{role}_{field}": value
    for role in ("AUTHOR", "COMMITTER")
    for field, value in (("NAME", "review-gate"), ("EMAIL", "review-gate@example.invalid"), ("DATE", "@0 +0000"))
}
# If `git merge-tree` finds a conflict, it exits with this status.
MERGE_CONFLICT = 1
# The fingerprint filed for a change with no differences at all, for which
# `git patch-id` prints nothing.
EMPTY_CHANGE = "empty"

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
READERS |= {"echo", "printf", "realpath", "readlink", "test", "[", "jq", "sha256sum", "du", "cmp", "cut"}
GIT_READERS = {"log", "show", "diff", "grep", "status", "blame", "ls-files", "ls-tree", "rev-parse"}
SHELLS = {"sh", "bash", "dash", "zsh"}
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
# commit through when the framework's config is missing; and without
# CLAUDE_CODE_CHILD_SESSION the hooks take the commit for a person's.
HOOK_OVERRIDE = re.compile(r"GIT_CONFIG(_[A-Z0-9_]+)?=|PRE_COMMIT_ALLOW_NO_CONFIG=|CLAUDE_CODE_CHILD_SESSION")
AGENT_MARKER = "CLAUDE_CODE_CHILD_SESSION"
# This advice goes at the end of a refusal. It helps an agent whose harmless
# command was refused. For example, the guard refuses every `awk` command that
# names a file in the hooks folder, because `awk` can write files.
ADVICE = (
    "To read a file, use `cat` or `sed -n 1,5p`. When you copy a file, write the full path of the new copy, as in `cp FILE /tmp/x`. "
    "To pass a long text to a command, save the text in a file and give the command the name of the file"
)
# This pattern also matches some commands that do not commit or push, such as
# `git log --grep push`. The guard uses the pattern only to refuse a tool call.
# A wrong match can make an agent reword a harmless command, but it never lets a
# commit or push skip a check.
MENTIONS_COMMIT_OR_PUSH = re.compile(r"\bgit\s+(.*\s)?(commit|push)\b", re.DOTALL)
ASSIGNMENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*=.*")
# The guard allows `sed` when it prints a range of lines, as in
# `sed -n 1,5p FILE`.
LINE_RANGE = re.compile(r"(\d+|\$)(,(\d+|\$))?p")
FIND_ACTIONS = ("-delete", "-exec", "-ok", "-fprint", "-fls")
# The guard allows `cp` with these options because they do not change the file
# that is copied. `cp -l` is refused because it makes a hard link. Someone who
# edits the link also edits the original file.
CP_OPTIONS = re.compile(r"-[aprRvLP]+")
# Matches `sudo` or `env -i` at the start of a command. If an option takes a
# value, as in `sudo -u name`, the command does not match.
PLAIN_PREFIXES = {"sudo", "env", "-", "-i", "-E", "--ignore-environment"}
# Matches a command that ends with a here-document. The first marker must be in
# quotes, as in `<<'EOF'`. Without the quotes, the shell would run any `$(...)`
# in the text.
HERE_DOCUMENT = re.compile(
    r"(?P<before>[^\n]*)<< *(?P<quote>['\"])(?P<end>\w+)(?P=quote)(?P<after>[^\n]*)\n"
    r"(?:(?!(?P=end)\n)[^\n]*\n)*(?P=end)\s*"
)
# The guard lets these MCP tools run even when their input contains `git commit`
# or `git push`. Agents use them to look things up and to write pull requests,
# issues, and comments.
MCP_READS = ("list_", "get_", "search_", "read_")
MCP_WRITES_TEXT = re.compile(r"(^|_)(pull_request|issue|comment)s?(_|$)")
# Commands that run the command after them (and their own options).
PREFIX_COMMANDS = {"env", "nice", "ionice", "time", "timeout", "command", "sudo", "nohup", "exec", "stdbuf", "xargs"}


def git(*args, cwd=None):
    out = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True)
    return out.stdout.strip()


def object_type(name, cwd=None):
    """Asks git for the type of an object, such as "tree" or "commit". If there is no such object, returns ""."""
    out = subprocess.run(["git", "cat-file", "-t", name], cwd=cwd, capture_output=True, text=True, check=False)
    return out.stdout.strip() if out.returncode == 0 else ""


def records_dir(cwd=None):
    common = git("rev-parse", "--path-format=absolute", "--git-common-dir", cwd=cwd)
    return Path(common) / "review-records"


def record_path(fingerprint, cwd=None):
    return records_dir(cwd) / f"change-{fingerprint}"


def tree_of(name, cwd=None):
    """Looks up `name` in git and returns the hash of its tree.

    `name` can be a commit, such as HEAD, or the hash of a tree. If git cannot find the name, the function returns "".
    """
    out = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"{name}^{{tree}}"],
        cwd=cwd,
        capture_output=True,
        text=True,
        check=False,
    )
    return out.stdout.strip() if out.returncode == 0 else ""


def empty_tree(cwd=None):
    out = subprocess.run(
        ["git", "hash-object", "-t", "tree", "--stdin"], cwd=cwd, input="", capture_output=True, text=True, check=True
    )
    return out.stdout.strip()


def change_fingerprint(base_tree, tree, cwd=None, context_lines=3):
    """git's patch ID for the change from one tree to another. If even one space or a file mode is different, the ID is different."""
    options = ["-p", f"-U{context_lines}", "--binary", "--full-index", "--no-renames", "--no-ext-diff"]
    diff = subprocess.run(
        ["git", "diff-tree", *options, base_tree, tree], cwd=cwd, capture_output=True, check=True
    ).stdout
    patch_id = subprocess.run(
        ["git", "patch-id", "--verbatim"], cwd=cwd, input=diff, capture_output=True, check=True
    ).stdout.split()
    return patch_id[0].decode() if patch_id else EMPTY_CHANGE


def write_record(path, content):
    """Writes the record to a second file, then renames that file. Even if the script stops halfway, every record is complete."""
    unfinished = path.with_name(f"unfinished-{path.name}")
    unfinished.write_text(json.dumps(content) + "\n", encoding="utf-8")
    unfinished.replace(path)


def scratch_commit(tree, *parents):
    """Makes a commit from a tree. No branch holds the commit. Returns the hash of the commit."""
    options = [word for parent in parents for word in ("-p", parent)]
    command = ["git", "commit-tree", tree, *options, "-m", "a change that review-gate moves"]
    env = {**os.environ, **SCRATCH_COMMIT}
    return subprocess.run(command, env=env, capture_output=True, text=True, check=True).stdout.strip()


def move_change(base_tree, tree, new_base):
    """Asks git to move a change to a new base. Returns the new tree. If git finds a conflict, returns ""."""
    start = scratch_commit(base_tree)
    sides = scratch_commit(new_base, start), scratch_commit(tree, start)
    out = subprocess.run(
        ["git", "merge-tree", "--write-tree", "--no-messages", *sides], capture_output=True, text=True, check=False
    )
    if out.returncode == MERGE_CONFLICT:
        return ""

    if out.returncode != 0:
        sys.exit(f"review-gate: `git merge-tree` failed. The gate needs git 2.38 or later. {out.stderr.strip()}")

    return out.stdout.strip()


def reviewed_changes():
    """Returns two trees for each reviewed change: the tree before the change and the tree after it.

    If git has deleted one of the two trees, the function leaves the change out.
    """
    records = [json.loads(path.read_text(encoding="utf-8")) for path in records_dir().glob("change-*")]
    changes = [(tree_of(record["base"]), tree_of(record["tree"])) for record in records]
    return [change for change in changes if all(change)]


def changes_protected_file(base_tree, tree):
    if not object_type(f"{base_tree}:{PROTECTED_FILES}"):
        return False
    protected = git("show", f"{base_tree}:{PROTECTED_FILES}").splitlines()
    changed = git("diff-tree", "-r", "-z", "--name-only", "--no-renames", base_tree, tree).split("\0")
    # Git's output ends with an empty name, and the list of protected files has
    # empty lines.
    both = set(protected) & set(changed) - {""}
    return bool(both)


def change_reviewed(base_tree, tree):
    """Returns true if a reviewer passed this change, or if git can move a reviewed change to `base_tree` and gets `tree`.

    If git moved the change, the function also writes a record for the moved change.
    """
    record_file = record_path(change_fingerprint(base_tree, tree))
    if record_file.is_file():
        return True

    if changes_protected_file(base_tree, tree):
        return False

    lines_id = change_fingerprint(base_tree, tree, context_lines=0)
    candidates = [change for change in reviewed_changes() if change_fingerprint(*change, context_lines=0) == lines_id]
    if not any(move_change(*change, base_tree) == tree for change in candidates):
        return False

    # Git can delete the files of the old review before the push. The moved
    # change gets a record too, and the push check finds that record.
    write_record(record_file, {"tree": tree, "base": base_tree, "moved": True})
    return True


def check_commit():
    tree = git("write-tree")
    head = tree_of("HEAD") or empty_tree()
    if tree == head:
        return 0

    if change_reviewed(head, tree):
        return 0
    print(f"review-gate: the staged change (tree {tree}) does not match any reviewed change.", file=sys.stderr)
    print(
        "review-gate: either it was not reviewed, or it was rebuilt on a newer main and now differs from what was\n"
        "review-gate: reviewed (for example it undoes something that landed first). Rebuild it by replaying its own\n"
        "review-gate: patch (`git cherry-pick`, or `git apply --3way --cached`), then have it reviewed against the\n"
        "review-gate: new main if it still differs (docs/process/review.md). If the change edits a protected file\n"
        "review-gate: and main changed a line near one of the edits, the change always needs a new review. To change\n"
        "review-gate: the last commit, use `git reset --soft HEAD~1` and commit again rather than `git commit --amend`.",
        file=sys.stderr,
    )
    return 1


def commits_to_push(environ):
    """Every local commit that no remote has yet, whichever refs this push names.

    pre-commit's pre-push hook names only the first ref with new commits
    (`git push origin main feature`, `--all`, and `--follow-tags` push more), so
    every branch and tag is checked, and HEAD for a detached checkout.
    """
    tips = ["--branches", "--tags", "HEAD"]
    # A push of a commit no branch holds (`git push origin SHA:refs/heads/x`).
    tips += [environ["PRE_COMMIT_TO_REF"]] if environ.get("PRE_COMMIT_TO_REF") else []
    remote_tip = environ.get("PRE_COMMIT_FROM_REF", ZERO)
    # The remote's tip may never have been fetched; --remotes still bounds the list.
    exclude = [f"^{remote_tip}"] if object_type(remote_tip) == "commit" else []
    return git("rev-list", *tips, *exclude, "--not", "--remotes").split()


def commit_reviewed(commit):
    """Returns true if a reviewer passed the change from the parent of a commit to the commit.

    The first commit in a repository has no parent. The function compares that commit with an empty tree.
    """
    parent = tree_of(f"{commit}^") or empty_tree()
    return change_reviewed(parent, tree_of(commit))


def check_push(environ):
    unreviewed = [c for c in commits_to_push(environ) if not commit_reviewed(c)]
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


def texts(entries, writer):
    """Returns everything that one writer wrote, in the order of the entries. `writer` is "user" or "assistant"."""
    return [text for entry in entries if entry.get("type") == writer for b in blocks(entry) for text in block_texts(b)]


def first_prompt(entries):
    """The text of the first message in a transcript, with its spacing evened out."""
    first_user = next((entry for entry in entries if entry.get("type") == "user"), {})
    return " ".join(" ".join(texts([first_user], "user")).split())


def last_words(entries):
    """The last text the reviewer wrote, whether in a reply or in what it handed to a tool."""
    written = texts(entries, "assistant")
    return written[-1] if written else ""


def record(event, repo, dry_run=False):
    path = event.get("agent_transcript_path")
    if not path or not Path(path).is_file():
        return 0
    entries = transcript_entries(path)
    if BRIEF_OPENING not in first_prompt(entries):
        return 0
    message = record_verdict(last_words(entries), repo, {"agent": event.get("agent_id"), "transcript": path}, dry_run)
    if message:
        print(message if dry_run else json.dumps({"systemMessage": message}))
    return 0


def record_verdict(text, repo, source, dry_run):
    """If the reviewer's last line is a passing verdict, records the reviewed change. Otherwise, returns ""."""
    found = VERDICT.fullmatch(text.strip().rpartition("\n")[2])
    if not found:
        return ""
    tree, base = found.groups()
    base_tree = tree_of(base, cwd=repo)
    if object_type(tree, cwd=repo) != "tree" or not base_tree:
        return ""
    fingerprint = change_fingerprint(base_tree, tree, cwd=repo)
    what = f"the change from {base[:12]} to tree {tree[:12]}"
    if dry_run:
        return f"review-gate: would record a passing review of {what}"
    records_dir(repo).mkdir(exist_ok=True)
    write_record(record_path(fingerprint, repo), {"tree": tree, "base": base, **source})
    return f"review-gate: recorded a passing review of {what}"


def file_verdict(line, dry_run):
    """Records a verdict line that the reviewer hands over. Cloud sessions need this because their hooks do not run."""
    if os.environ.get("CLAUDE_CODE_REMOTE") != "true":
        print("review-gate: file-verdict works only in a Claude Code cloud session", file=sys.stderr)
        return 1
    message = record_verdict(line, None, {"filed_by_hand": True}, dry_run)
    if not message:
        print("review-gate: no review recorded: not a passing verdict line for a tree and base here", file=sys.stderr)
        return 1
    print(message)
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
        # In `2>/dev/null`, the 2 belongs to the redirection.
        if is_operator and token[0] in "<>" and words and words[-1].isdigit():
            words.pop()
        if previous == "<":
            continue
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
    # `nice -n 5`, `sudo -u name`, and the like can come before git with any options, so look for the word git.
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
        # With only the name of a setting, `git config core.hooksPath` prints its value.
        return any(word in GIT_CONFIG_READS for word in rest) or (len(rest) == 1 and not rest[0].startswith("-"))
    if subcommand:
        return subcommand in GIT_READERS
    name = Path(command[0]).name
    return name in READERS or (name in FORMS_THAT_READ and FORMS_THAT_READ[name](command[1:]))


def sed_only_prints(words):
    if words[:1] != ["-n"] or not LINE_RANGE.fullmatch("".join(words[1:2])):
        return False
    return not any(word.startswith("-") for word in words[2:])


def sort_only_prints(words):
    return not any(word.startswith("--") or re.match(r"-\w*o", word) for word in words)


def passes_on_hook_names(parsed):
    """Returns true if `find` pipes its results into a command that might change them, as in `find .git/hooks | xargs rm`."""
    commands = [command_words(words) for words, _ in parsed]
    finds = [words for words in commands if words and Path(words[0]).name == "find"]
    if not any(PROTECTED.search(word) for words in finds for word in words):
        return False
    return not all(only_reads(words) or words[0] == "cd" for words in commands)


def find_only_lists(words):
    return not any(word.startswith(FIND_ACTIONS) for word in words)


def shell_only_parses(words):
    """Returns true if the command only looks for syntax errors in a script, as `sh -n FILE` does."""
    return words[:1] == ["-n"] and not any(word.startswith(("-", "+")) for word in words[1:])


def copies_out_of_git(words):
    """Checks that `cp` copies to an absolute path, and that no folder in that path is named .git."""
    options = [word for word in words if word.startswith("-")]
    paths = [word for word in words if not word.startswith("-")]
    if not paths[1:] or not all(CP_OPTIONS.fullmatch(option) for option in options):
        return False
    target = paths[-1].lower()
    # The guard refuses a relative path because the current folder might be
    # inside .git. It refuses variables and wildcards because it cannot tell
    # which path the shell will fill in.
    if not target.startswith(("/", "~/")) or re.search(r"[$`*?\[{]", target):
        return False
    return not PROTECTED.search(target) and ".git" not in Path(target).parts


FORMS_THAT_READ = {
    "sed": sed_only_prints,
    "sort": sort_only_prints,
    "find": find_only_lists,
    "cp": copies_out_of_git,
    **dict.fromkeys(SHELLS, shell_only_parses),
}


def skips_hooks(subcommand, rest):
    """Whether `git commit` or `git push` is told to skip its hooks."""
    if subcommand not in ("commit", "push"):
        return False
    for word, previous in zip(rest, ["", *rest], strict=False):
        if word == "--":
            return False
        if subcommand == "commit" and previous in COMMIT_VALUE_OPTIONS:
            continue
        # git accepts a shortened long option if only one option starts that
        # way. The guard refuses `--no-verify` and every shortened form of it
        # from `--no-v` up.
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
    """The command string handed to `sh -c`, `bash -c`, or `eval`, if any."""
    if command[:1] == ["eval"]:
        return " ".join(command[1:])
    if command[1:2] != ["-c"] or Path(command[0]).name not in SHELLS:
        return None
    return command[2] if command[2:] else None


def refusal(words, writes):
    """Why one simple command must not run, or None."""
    if any(PROTECTED.search(target) for target in writes):
        return "writes to git's hooks or the review records"
    if any(word.startswith("SKIP=") and "review-gate" in word for word in words):
        return "skips the review gate's hooks"
    if any(word.startswith("SKIP=") and "check-change-size" in word for word in words):
        return "skips the change-size check, which only the owner may waive"
    command = command_words(words)
    if "file-verdict" in without_messages(command) and not only_reads(command):
        return "files a verdict by hand where the reviewer's hook records it"
    if command[:2] == ["pre-commit", "uninstall"]:
        return "removes git's hooks"
    if any(PROTECTED.search(word) for word in without_messages(command)) and not only_reads(command):
        return f"might change git's hooks, the review records, or core.hooksPath. {ADVICE}"
    subcommand, rest = git_subcommand(command)
    if skips_hooks(subcommand, rest):
        advice = ". To see which commits you still have to push, run `git log HEAD --not --remotes`"
        return "skips git's hooks" + (advice if "--dry-run" in rest else "")
    nested = shell_argument(command)
    return guard_command(nested) if nested else None


def guard_command(command):
    """Why a shell command must not run, or None."""
    command = without_here_document(command)
    parsed = segments(command)
    if parsed is None:
        # The shell may still read what shlex cannot, such as a here-document
        # holding an apostrophe, so anything that names the gate's parts is refused.
        words = command.split()
        mentions = any(PROTECTED.search(word) for word in words) or "--no-v" in command or "SKIP=" in command
        mentions = mentions or "GIT_CONFIG" in command or "PRE_COMMIT_ALLOW_NO_CONFIG" in command
        mentions = mentions or "CLAUDE_CODE_CHILD_SESSION" in command or "file-verdict" in command
        return f"mentions the review gate in a command that the guard could not read. {ADVICE}" if mentions else None
    if commits_or_pushes(parsed) and any(overrides_hooks(words) for words, _ in parsed):
        return "changes git's or the hook framework's settings for a commit or push"
    if MENTIONS_COMMIT_OR_PUSH.search(command) and any(
        drops_environment(words) and not plainly_reads_git(words) for words, _ in parsed
    ):
        return "runs git through sudo or env -i, which drop CLAUDE_CODE_CHILD_SESSION and so its hooks' checks"
    if passes_on_hook_names(parsed):
        return f"might change git's hooks or the review records. {ADVICE}"
    return next((why for words, writes in parsed if (why := refusal(words, writes))), None)


def without_here_document(command):
    """Removes the text of a here-document from a command that saves the text or uses it as a commit message.

    Returns any other command unchanged.
    """
    found = HERE_DOCUMENT.fullmatch(command.strip())
    # The shell reads `<<'EOF'` as plain text if it is inside double quotes.
    if not found or segments(found["before"]) is None:
        return command
    opening = f"{found['before']} {found['after']}"
    if re.search(r"[;&|()<$`]", opening):
        return command
    parsed = segments(opening)
    words = command_words(parsed[0][0]) if parsed else []
    commits_text = git_subcommand(words)[0] == "commit" and words[-2:] == ["-F", "-"]
    return opening if words == ["cat"] or commits_text else command


def plainly_reads_git(words):
    """Returns true if the command uses `sudo` or `env -i` to run a read-only git command such as `sudo git log`."""
    command = list(itertools.dropwhile(lambda word: word in PLAIN_PREFIXES, words))
    return command[:1] == ["git"] and "".join(command[1:2]) in GIT_READERS


def overrides_hooks(words):
    """Whether a segment's settings or command words, message text aside, change how git's hooks run."""
    command = command_words(words)
    kept = words[: len(words) - len(command)] + without_messages(command)
    return any(HOOK_OVERRIDE.search(word) for word in kept)


def drops_environment(words):
    """Whether a segment starts a command through `sudo`, or through `env -i` and its spellings."""
    for index, word in enumerate(words):
        name = Path(word).name
        if name == "sudo":
            return True
        if name != "env":
            continue
        options = itertools.takewhile(lambda option: option.startswith("-"), words[index + 1 :])
        if any(option == "-" or option.startswith("--i") or re.fullmatch(r"-\w*i\w*", option) for option in options):
            return True
    return False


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
            return deny("writes to git's hooks, git's config, or the review records")
    if drops_gate_hooks(tool_input):
        return deny("removes the review gate's hooks from .pre-commit-config.yaml")
    if commits_through_mcp(event.get("tool_name", ""), tool_input):
        return deny("commits or pushes through an MCP tool, which git's hooks do not check")
    command = tool_input.get("command", "")
    if os.environ.get(AGENT_MARKER) != "1" and MENTIONS_COMMIT_OR_PUSH.search(command):
        return deny(f"commits or pushes from a Claude Code older than v2.1.172, which does not set {AGENT_MARKER}=1")
    why = guard_command(command)
    return deny(why) if why else 0


def commits_through_mcp(tool, tool_input):
    """Returns true if an MCP tool might commit or push.

    Git's hooks check a commit only when CLAUDE_CODE_CHILD_SESSION is set. MCP
    servers do not set it.
    """
    if not tool.startswith("mcp__"):
        return False
    action = tool.rsplit("__", 1)[-1].lower()
    if action.startswith(MCP_READS):
        return False
    if re.search("commit|push", action):
        return True
    return not MCP_WRITES_TEXT.search(action) and bool(MENTIONS_COMMIT_OR_PUSH.search(json.dumps(tool_input)))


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
    commands.add_parser("check-commit", help="refuse a staged change with no passing review")
    commands.add_parser("check-push", help="refuse pushing a commit whose change has no passing review")
    record_parser = commands.add_parser("record", help="record a reviewer's passing verdict (SubagentStop hook)")
    record_parser.add_argument("--repo", required=True, help="the repository whose records to write")
    record_parser.add_argument("--dry-run", action="store_true", help="say what would be recorded, write nothing")
    file_parser = commands.add_parser("file-verdict", help="record the reviewer's verdict line where no hook runs")
    file_parser.add_argument("line", help="the verdict line, exactly as the reviewer's report ends")
    file_parser.add_argument("--dry-run", action="store_true", help="say what would be recorded, write nothing")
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
    if args.command == "file-verdict":
        return file_verdict(args.line, args.dry_run)
    event = json.load(sys.stdin)
    if args.command == "record":
        return record(event, args.repo, args.dry_run)
    return guard(event, args.only_mentioning)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
