"""Tests scripts/review-gate.py and scripts/run-review-gate.sh on throwaway
repositories and fixture transcripts. Run it from anywhere:

    python3 scripts/tests/test-review-gate.py
"""

import importlib.util
import json
import os
import shlex
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
GATE = ROOT / "scripts" / "review-gate.py"
WRAPPER = ROOT / "scripts" / "run-review-gate.sh"
CALLERS_TEST = ROOT / "scripts" / "tests" / "test-review-gate-callers.py"
BRIEF_SOURCE = ROOT / "docs" / "process" / "review.md"
PROTECTED_FILES = "docs/process/protected-files.txt"
ZERO = "0" * 40
# git gives this ID to a tree with no files. The gate compares a repository's
# first commit with it.
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
REFUSED = 1
# When git runs a hook, it sets environment variables that point at the
# repository being committed to. Some hold an absolute path, such as
# GIT_INDEX_FILE during `git commit -a`. If a hook runs these tests, the variables
# reach every git command that a test runs in a throwaway repository, and the
# command writes to the repository being committed to. The tests hide them, and
# also SKIP, which a person may have set for other pre-commit hooks.
OUTER_GIT_VARIABLES = ("GIT_INDEX_FILE", "GIT_DIR", "GIT_WORK_TREE", "GIT_OBJECT_DIRECTORY", "GIT_COMMON_DIR", "SKIP")
# Claude Code (https://claude.com/product/claude-code) sets this variable when
# it runs a command. If a person runs the command, the variable is missing and
# the gate lets the command through.
AGENT_MARKER = "CLAUDE_CODE_CHILD_SESSION"
PASSING_VERDICTS = (
    "nothing needs changing",
    "only minor findings",
    "judgment call recorded",
    "owner approved as it stands",
)

# Shell commands the guard must refuse.
DENIED = (
    "git commit --no-verify -m x",
    "git commit --no-v -m x",
    "git commit --no-veri -m x",
    "git push --no-verify",
    "git commit -n -m x",
    "git commit -anm x",
    "git -C repo commit --no-verify",
    "/usr/bin/git commit --no-verify",
    "git status && git commit --no-verify",
    "git status\ngit commit --no-verify",
    "echo hi; git push --no-verify origin main",
    "git status | git commit --no-verify",
    "SKIP=review-gate-commit git commit -m x",
    "SKIP=check-change-size git commit -m x",
    "env SKIP=review-gate-push git push",
    "git -c core.hooksPath=/dev/null commit -m x",
    "git config core.hooksPath /tmp/hooks",
    "git config CORE.HOOKSPATH /tmp/hooks",
    "git config --unset core.hooksPath",
    "rm .git/hooks/pre-commit",
    "echo x > .git/hooks/pre-commit",
    "cat notes >> .git/review-records/abc",
    "tee .git/review-records/abc",
    "cp evil /repo/.git/hooks/pre-push",
    "pre-commit uninstall",
    "bash -c 'git commit --no-verify'",
    "sh -c 'rm .git/hooks/pre-commit'",
    "eval git commit --no-verify",
    "echo 'unbalanced .git/hooks",
    "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/dev/null git commit -m x",
    "env GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hookspath GIT_CONFIG_VALUE_0=/tmp git push",
    "GIT_CONFIG_PARAMETERS=\"'core.hooksPath'='/dev/null'\" git commit -m x",
    "GIT_CONFIG_GLOBAL=/tmp/gitconfig git commit -m x",
    "GIT_CONFIG_SYSTEM=/tmp/gitconfig git push",
    "export GIT_CONFIG_GLOBAL=/tmp/gitconfig; git commit -m x",
    "env GIT_CONFIG_GLOBAL=/tmp/gitconfig git commit -m x",
    "env git commit --no-verify",
    "nice -n 5 git commit --no-verify",
    "time git push --no-verify",
    "command git commit --no-verify",
    "sudo -u someone git commit --no-verify",
    "nohup git push --no-verify",
    "sudo rm .git/hooks/pre-commit",
    "timeout 60 git commit --no-verify",
    "ionice -c3 git commit --no-verify",
    "stdbuf -o0 git push --no-verify",
    "echo | xargs git commit --no-verify",
    "PRE_COMMIT_ALLOW_NO_CONFIG=1 git commit -m x",
    "env PRE_COMMIT_ALLOW_NO_CONFIG= git push",
    "export PRE_COMMIT_ALLOW_NO_CONFIG=1; git commit -m x",
    "echo '[core]' >> .git/config",
    "sed -i s/a/b/ /repo/.git/config",
    "CLAUDE_CODE_CHILD_SESSION= git commit -m x",
    "env -u CLAUDE_CODE_CHILD_SESSION git push",
    "unset CLAUDE_CODE_CHILD_SESSION; git commit -m x",
    "env --unset=CLAUDE_CODE_CHILD_SESSION git commit -m x",
    "env -i git commit -m x",
    "env -i PATH=/usr/bin git push",
    "env - git commit -m x",
    "env --ignore-environment git commit -m x",
    "bash -c 'env -i git commit -m x'",
    "env -i bash -c 'git commit -m x'",
    "sudo git push",
    "sudo -E git commit -m x",
    "sh scripts/run-review-gate.sh file-verdict 'Review verdict: x'",
    "sh scripts/run-review-gate.sh file-verdict 'x'\ncat <<EOF\nit's\nEOF",
    "jq . x.json > .git/config",
    "sed -n -i 1,5p .git/config",
    "sed -n 'w notes' .git/config",
    "sed -n 1,5p notes -i .git/config",
    "sort -o .git/config .git/config",
    "sort .git/config -uo .git/config",
    "sort --output=notes .git/config",
    "find .git/hooks -type f -delete",
    "find .git/hooks -exec rm {} +",
    "find .git/hooks -fprint .git/hooks/x",
    "find .git/hooks -type f | xargs rm",
    "find .git/hooks -type f -print0 | xargs -0 rm -f",
    "/usr/bin/find .git/hooks -type f | xargs rm",
    "find .git/hooks -name 'pre-*' | while read f; do rm \"$f\"; done",
    "rm $(find .git/hooks -type f)",
    "sh .git/hooks/pre-commit",
    "bash -n +n .git/hooks/pre-commit",
    "awk 1 .git/config",
    "cp -r /tmp/x/.git/hooks .git/",
    "cp -r /tmp/x/.git/hooks /repo/.GIT",
    "cp -t .git/hooks /tmp/.git/hooks/x /tmp/y",
    "cp -l .git/hooks/pre-commit /tmp/x",
    "cp /tmp/.git/hooks/x $target",
    "cp .git/hooks/pre-commit",
    "cd .git && cp -r /tmp/x/.git/hooks .",
    "cp -r /tmp/x/.git/hooks /repo/.git < /tmp/y",
    "cp -r /tmp/x/.git/hooks /repo/.git 2>/dev/null",
    "sudo sh -c 'git commit -m x'",
    "sudo sh -c 'git commit -m x' git log",
    "sudo git -c core.pager='git commit -m x' log",
    "sudo GIT_PAGER='git commit -m x' git log",
    "env -i -S 'git commit -m' git log",
    "sudo git log && sudo git commit -m x",
    "git push --dry-run --no-verify",
    "cat > .git/hooks/x <<'EOF'\ntext\nEOF",
    "cat <<'EOF' > .git/hooks/x\ntext\nEOF",
    "git commit --no-verify -F - <<'EOF'\ntext\nEOF",
    "cat <<'EOF' | sh\nrm .git/hooks/x\nEOF",
    "cat > >(sh) <<'EOF'\nrm .git/hooks/x\nEOF",
    "sh <<'EOF'\nrm .git/hooks/x\nEOF",
    "cat > x.sh <<'EOF'\nrm .git/hooks/x\nEOF\nsh x.sh",
    "cat > x.sh <<'EOF'\ntext\nEOF\nrm .git/hooks/x\nEOF",
    "cat > x <<EOF\n$(rm .git/hooks/x)\nEOF",
    "git commit -m \"<<'EOF'\" -F -\nrm .git/hooks/x\nEOF",
)

# Shell commands the guard must let through.
ALLOWED = (
    "git commit -m x",
    "git push origin main",
    "git commit -m 'never use --no-verify'",
    "git commit -m x -- --no-verify",
    "git commit --no-edit",
    "git --no-pager log",
    "git log -n 5",
    "git commit -m x && echo done",
    "git log --grep review-records",
    "grep -rn core.hooksPath .",
    "cat .git/hooks/pre-commit",
    "ls .git/review-records",
    "echo .git/hooks",
    "git config --get core.hooksPath",
    "git config core.hooksPath",
    "git status; ls",
    "echo 'unbalanced quote",
    "GIT_INDEX_FILE=.git/index-next git commit -m x",
    "GIT_CONFIG_GLOBAL=/tmp/gitconfig git log",
    "git commit -m 'Explain core.hooksPath'",
    "git commit --message 'Keep review-records out of the tree'",
    "git commit --message='Name .git/hooks in the guide'",
    "sudo cat .git/hooks/pre-commit",
    "cat .git/config",
    "PRE_COMMIT_ALLOW_NO_CONFIG=1 pre-commit run --all-files",
    "echo $CLAUDE_CODE_CHILD_SESSION",
    "git commit -m 'Name CLAUDE_CODE_CHILD_SESSION in the guide'",
    "env -i cargo test",
    "grep -n file-verdict docs/process/review.md",
    "git commit -m 'Explain file-verdict'",
    "jq .hooks .git/config",
    "sha256sum .git/hooks/pre-commit",
    "du -sh .git/hooks",
    "cmp .git/config notes",
    "cut -c1-80 .git/config",
    "git ls-tree HEAD .git/hooks",
    "sed -n 1,5p .git/config",
    "sed -n '3,$p' .git/config notes",
    "sort -u .git/config",
    "sort -t = -k 2 .git/config",
    "find .git/hooks -type f -name 'pre-*'",
    "sh -n .git/hooks/pre-commit",
    "cp .git/hooks/pre-commit /tmp/x",
    "cp -rp .git/hooks /tmp/hooks-copy",
    "cp .git/hooks/pre-commit /tmp/x 2>/dev/null",
    "cd /repo && find .git/hooks -type f | sort | head",
    "sudo git log --grep push",
    "env -i git log --grep push",
    "cat > /tmp/notes.md <<'EOF'\nNever delete .git/hooks or use --no-verify; it's a rule.\nEOF",
    "cat << 'EOF' > /tmp/notes.md\ngit config core.hooksPath x\nEOF\n",
    "git commit -q -F - <<'EOF'\nIt's about core.hooksPath\nEOF",
)


def guard_event(tool_input, tool="Bash", cwd="/work"):
    return json.dumps({"tool_name": tool, "tool_input": tool_input, "cwd": cwd})


def isolated(env=None, agent=False):
    """The environment (this process's by default) without the outer run's git variables, SKIP, and agent marker.

    With `agent`, the marker is set, as in a command Claude Code runs.
    """
    hidden = (*OUTER_GIT_VARIABLES, AGENT_MARKER)
    clean = {key: value for key, value in (env or os.environ).items() if key not in hidden}
    return {**clean, AGENT_MARKER: "1"} if agent else clean


def run(command, cwd, stdin="", env=None, agent=False):
    """Runs a command for the tests; every git call, gate, and hook run in them goes through here."""
    environment = isolated(env, agent)
    return subprocess.run(command, cwd=cwd, input=stdin, capture_output=True, text=True, env=environment, check=False)


def gate(*args, cwd=ROOT, stdin="", env=None, agent=False):
    return run(["python3", str(GATE), *args], cwd, stdin, env, agent)


def denied(result):
    """Whether a guard run refused the tool call with Claude Code's JSON decision."""
    if not result.stdout.strip():
        return False
    output = json.loads(result.stdout)
    return output["hookSpecificOutput"]["permissionDecision"] == "deny"


def load_callers_test():
    spec = importlib.util.spec_from_file_location("review_gate_callers", CALLERS_TEST)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def hook_command(repo, *args):
    """A command line as the hooks run the gate: the committed wrapper, through the shared loader."""
    return ["sh", "-c", load_callers_test().LOADER, str(repo), *args]


class Repo:
    """A throwaway git repository, with one commit unless told otherwise."""

    def __init__(self, test, first_commit=True):
        self.folder = Path(tempfile.mkdtemp())
        test.addCleanup(shutil.rmtree, self.folder)
        self.path = self.folder / "repo"
        self.path.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "test")
        self.git("config", "user.email", "test@example.invalid")
        if first_commit:
            self.commit("first")

    def git(self, *args, env=None):
        result = run(["git", *args], self.path, env=env)
        if result.returncode != 0:
            raise AssertionError(f"git {' '.join(args)}: {result.stderr}")
        return result.stdout.strip()

    def commit(self, name):
        (self.path / f"{name}.txt").write_text(name)
        self.git("add", f"{name}.txt")
        self.git("commit", "-q", "-m", name)
        return self.git("rev-parse", "HEAD")

    def staged_tree(self):
        (self.path / "staged.txt").write_text("staged")
        self.git("add", "staged.txt")
        return self.git("write-tree")

    def stage(self, name, text):
        """Writes and stages one file, and returns the staged tree."""
        (self.path / name).write_text(text)
        self.git("add", name)
        return self.git("write-tree")

    def write_transcript(self, entries):
        """Writes a transcript beside the repository. A string entry is written as it is."""
        path = self.folder / "transcript.jsonl"
        lines = [entry if isinstance(entry, str) else json.dumps(entry) for entry in entries]
        path.write_text("\n".join(lines) + "\n")
        return path

    def record_files(self):
        common = Path(self.git("rev-parse", "--path-format=absolute", "--git-common-dir"))
        folder = common / "review-records"
        return sorted(folder.iterdir()) if folder.is_dir() else []

    def records(self):
        """The (tree, base) of every recorded review."""
        return [tuple(json.loads(path.read_text())[key] for key in ("tree", "base")) for path in self.record_files()]

    def review(self, tree, base):
        """Records a passing review of the change from base to tree, as the reviewer's hook does."""
        transcript = self.write_transcript([user(brief()), assistant(review(tree, base))])
        event = json.dumps({"agent_transcript_path": str(transcript)})
        result = gate("record", "--repo", str(self.path), stdin=event)
        if result.returncode != 0:
            raise AssertionError(result.stderr)

    def copy_gate(self, wrapper=True):
        """Copies the gate (and the wrapper) into scripts/ and commits them."""
        (self.path / "scripts").mkdir(exist_ok=True)
        shutil.copy(GATE, self.path / "scripts" / "review-gate.py")
        if wrapper:
            shutil.copy(WRAPPER, self.path / "scripts" / "run-review-gate.sh")
        self.git("add", "scripts")

    def wrapper(self, *args, stdin="", agent=True):
        return run(["sh", str(self.path / "scripts" / "run-review-gate.sh"), *args], self.path, stdin, agent=agent)


def brief():
    """The brief exactly as docs/process/review.md prints it, below its "---" line."""
    text = BRIEF_SOURCE.read_text(encoding="utf-8")
    return text.split("Copy from here down.\n\n---\n\n", 1)[1]


def user(text):
    return {"type": "user", "message": {"role": "user", "content": text}}


def assistant(text):
    return {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": text}]}}


def review(tree, base, verdict="nothing needs changing"):
    return f"Verdict: nothing needs changing\n\nNo findings.\n\nReview verdict: {verdict} (tree {tree}, base {base})"


class IsolationTest(unittest.TestCase):
    def test_throwaway_repositories_leave_the_outer_index_alone(self):
        outer = Repo(self)
        index = outer.folder / "outer-index"
        shutil.copy(outer.path / ".git" / "index", index)
        before = index.read_bytes()
        with mock.patch.dict(os.environ, {"GIT_INDEX_FILE": str(index)}):
            repo = Repo(self)
            repo.commit("second")
            repo.staged_tree()
        self.assertEqual(index.read_bytes(), before)


class GuardTest(unittest.TestCase):
    def guard(self, tool_input, *options, tool="Bash", cwd="/work", agent=True):
        return gate("guard", *options, stdin=guard_event(tool_input, tool, cwd), agent=agent)

    def test_refuses_commits_and_pushes_from_a_claude_code_without_the_marker(self):
        for command in ("git commit -m x", "git push origin main"):
            with self.subTest(command=command):
                self.assertTrue(denied(self.guard({"command": command}, agent=False)))
        self.assertFalse(denied(self.guard({"command": "git status"}, agent=False)))

    def test_refuses_commits_and_pushes_through_an_mcp_tool(self):
        for tool in ("mcp__git__git_commit", "mcp__git__git_push", "mcp__git__git_create_commit"):
            with self.subTest(tool=tool):
                self.assertTrue(denied(self.guard({"message": "x"}, tool=tool)))
        self.assertTrue(denied(self.guard({"command": "git commit -m x"}, tool="mcp__terminal__run_command")))
        for tool in ("mcp__memory__memory_read", "mcp__github__list_commits", "mcp__git__git_log"):
            with self.subTest(tool=tool):
                self.assertFalse(denied(self.guard({"query": "x"}, tool=tool)))
        self.assertFalse(denied(self.guard({"command": "cargo test"}, tool="mcp__terminal__run_command")))

    def test_lets_an_mcp_tool_write_about_commits_and_pushes(self):
        for tool in ("create_pull_request", "add_issue_comment", "issue_write", "search_code", "get_file_contents"):
            with self.subTest(tool=tool):
                self.assertFalse(denied(self.guard({"body": "Run git commit, then push"}, tool=f"mcp__github__{tool}")))
        for tool in ("push_files", "create_commit_comment_and_push", "tissue_run"):
            with self.subTest(tool=tool):
                self.assertTrue(denied(self.guard({"body": "git commit -m x"}, tool=f"mcp__github__{tool}")))

    def test_a_refusal_names_a_command_that_works(self):
        cases = (
            ("awk 1 .git/config", "sed -n"),
            ("cp .git/hooks/pre-commit ../backup/", "full path"),
            ("git push --dry-run --no-verify", "git log HEAD --not --remotes"),
            ("gh pr create --body 'explains core.hooksPath'", "in a file"),
        )
        for command, advice in cases:
            with self.subTest(command=command):
                self.assertIn(advice, self.guard({"command": command}).stdout)

    def test_refuses_commands_that_skip_or_change_the_hooks(self):
        for command in DENIED:
            with self.subTest(command=command):
                self.assertTrue(denied(self.guard({"command": command})))

    def test_lets_other_commands_through(self):
        for command in ALLOWED:
            with self.subTest(command=command):
                result = self.guard({"command": command})
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertFalse(denied(result))

    def test_refuses_writing_or_editing_hook_and_record_files(self):
        cases = (
            ("Write", {"file_path": "/repo/.git/hooks/pre-commit"}),
            ("Edit", {"file_path": "/repo/.git/review-records/abc"}),
            ("NotebookEdit", {"notebook_path": "/repo/.git/review-records/x.ipynb"}),
        )
        for tool, tool_input in cases:
            with self.subTest(tool=tool):
                self.assertTrue(denied(self.guard(tool_input, tool=tool)))

    def test_lets_ordinary_file_edits_through(self):
        self.assertFalse(denied(self.guard({"file_path": "/repo/src/lib.rs"}, tool="Edit")))

    def test_refuses_writing_or_editing_git_config(self):
        for tool, tool_input in (
            ("Write", {"file_path": "/repo/.git/config", "content": "[core]\n"}),
            ("Edit", {"file_path": "/repo/.git/config", "old_string": "a", "new_string": "b"}),
        ):
            with self.subTest(tool=tool):
                self.assertTrue(denied(self.guard(tool_input, tool=tool)))

    def test_refuses_dropping_the_gate_hooks_from_the_pre_commit_config(self):
        path = "/repo/.pre-commit-config.yaml"
        both = "- id: review-gate-commit\n- id: review-gate-push\n"
        cases = (
            ("Write", {"file_path": path, "content": "- id: review-gate-commit\n"}, True),
            ("Write", {"file_path": path, "content": both}, False),
            ("Edit", {"file_path": path, "old_string": "- id: review-gate-push\n", "new_string": ""}, True),
            ("Edit", {"file_path": path, "old_string": both, "new_string": both + "- id: typos\n"}, False),
            ("Edit", {"file_path": path, "old_string": "- id: typos\n", "new_string": ""}, False),
        )
        for tool, tool_input, refused in cases:
            with self.subTest(tool=tool, tool_input=tool_input):
                self.assertEqual(denied(self.guard(tool_input, tool=tool)), refused)

    def test_only_mentioning_judges_only_tool_calls_that_name_the_text(self):
        command = "git -C /work/dispatch-r commit --no-verify"
        self.assertTrue(denied(self.guard({"command": command}, "--only-mentioning", "dispatch-r")))
        other = "git -C /work/elsewhere commit --no-verify"
        self.assertFalse(denied(self.guard({"command": other}, "--only-mentioning", "dispatch-r")))

    def test_only_mentioning_also_reads_the_session_folder(self):
        tool_input = {"command": "git commit --no-verify"}
        result = self.guard(tool_input, "--only-mentioning", "dispatch-r", cwd="/work/dispatch-r")
        self.assertTrue(denied(result))


class RecordTest(unittest.TestCase):
    def setUp(self):
        self.repo = Repo(self)
        self.base = self.repo.git("rev-parse", "HEAD")
        self.tree = self.repo.staged_tree()
        self.passed = [(self.tree, self.base)]

    def record(self, entries, *options, key="agent_transcript_path"):
        transcript = self.repo.write_transcript(entries)
        event = json.dumps({key: str(transcript), "agent_id": "a1"})
        result = gate("record", *options, "--repo", str(self.repo.path), stdin=event)
        self.assertEqual(result.returncode, 0, result.stderr)
        return self.repo.records()

    def test_records_a_reviewer_briefed_exactly_as_review_md_prints_it(self):
        self.assertEqual(self.record([user(brief()), assistant(review(self.tree, self.base))]), self.passed)

    def test_records_every_passing_verdict(self):
        for verdict in PASSING_VERDICTS:
            with self.subTest(verdict=verdict):
                shutil.rmtree(Path(self.repo.git("rev-parse", "--absolute-git-dir")) / "review-records", True)
                entries = [user(brief()), assistant(review(self.tree, self.base, verdict))]
                self.assertEqual(self.record(entries), self.passed)

    def test_ignores_a_verdict_that_is_not_listed(self):
        self.assertEqual(self.record([user(brief()), assistant(review(self.tree, self.base, "changes needed"))]), [])

    def test_ignores_a_verdict_line_with_no_base(self):
        line = f"Review verdict: nothing needs changing (tree {self.tree})"
        self.assertEqual(self.record([user(brief()), assistant(line)]), [])

    def test_accepts_a_tree_as_the_base(self):
        base_tree = self.repo.git("rev-parse", "HEAD^{tree}")
        self.assertEqual(
            self.record([user(brief()), assistant(review(self.tree, base_tree))]), [(self.tree, base_tree)]
        )

    def test_records_an_empty_change(self):
        self.record([user(brief()), assistant(review(self.tree, self.tree))])
        self.assertEqual(len(self.repo.record_files()), 1)

    def test_ignores_a_passing_verdict_that_is_not_the_last_line(self):
        report = review(self.tree, self.base)
        for ending in ("Do not record that verdict. One finding is still open.", "**Review verdict: changes needed**"):
            with self.subTest(ending=ending):
                self.assertEqual(self.record([user(brief()), assistant(f"{report}\n\n{ending}")]), [])

    def test_ignores_a_verdict_before_the_last_message(self):
        entries = [user(brief()), assistant(review(self.tree, self.base)), assistant("One more thing: a finding.")]
        self.assertEqual(self.record(entries), [])

    def test_ignores_a_hash_that_is_not_a_tree(self):
        self.assertEqual(self.record([user(brief()), assistant(review(self.base, self.base))]), [])
        self.assertEqual(self.record([user(brief()), assistant(review("1" * 40, self.base))]), [])

    def test_ignores_a_base_that_does_not_resolve(self):
        self.assertEqual(self.record([user(brief()), assistant(review(self.tree, "1" * 40))]), [])

    def test_ignores_a_subagent_that_was_not_given_the_brief(self):
        self.assertEqual(self.record([user("Build the feature."), assistant(review(self.tree, self.base))]), [])

    def test_skips_malformed_transcript_lines(self):
        entries = [user(brief()), "{not json", "[1, 2]", assistant(review(self.tree, self.base))]
        self.assertEqual(self.record(entries), self.passed)

    def test_dry_run_says_what_it_would_record_and_writes_nothing(self):
        transcript = self.repo.write_transcript([user(brief()), assistant(review(self.tree, self.base))])
        event = json.dumps({"agent_transcript_path": str(transcript)})
        result = gate("record", "--dry-run", "--repo", str(self.repo.path), stdin=event)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(self.tree[:12], result.stdout)
        self.assertEqual(self.repo.records(), [])

    def test_reads_only_the_subagent_transcript(self):
        entries = [user(brief()), assistant(review(self.tree, self.base))]
        self.assertEqual(self.record(entries, key="transcript_path"), [])

    def file_verdict(self, line, *options, cloud="true"):
        env = {**os.environ, "CLAUDE_CODE_REMOTE": cloud}
        return gate("file-verdict", *options, line, cwd=self.repo.path, env=env)

    def test_refuses_to_file_a_verdict_outside_the_cloud(self):
        line = f"Review verdict: nothing needs changing (tree {self.tree}, base {self.base})"
        result = self.file_verdict(line, cloud="")
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("only in a Claude Code cloud session", result.stderr)
        self.assertEqual(self.repo.records(), [])

    def test_files_every_passing_verdict_line(self):
        for verdict in PASSING_VERDICTS:
            with self.subTest(verdict=verdict):
                shutil.rmtree(Path(self.repo.git("rev-parse", "--absolute-git-dir")) / "review-records", True)
                result = self.file_verdict(f"Review verdict: {verdict} (tree {self.tree}, base {self.base})")
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn("recorded a passing review", result.stdout)
                self.assertEqual(self.repo.records(), self.passed)

    def test_a_filed_verdict_lets_only_its_own_change_through(self):
        self.file_verdict(f"Review verdict: nothing needs changing (tree {self.tree}, base {self.base})")
        self.assertEqual(gate("check-commit", cwd=self.repo.path).returncode, 0)
        self.repo.stage("unreviewed.txt", "x\n")
        self.assertEqual(gate("check-commit", cwd=self.repo.path).returncode, REFUSED)

    def test_refuses_to_file_a_line_that_passes_nothing(self):
        lines = (
            f"Review verdict: changes needed (tree {self.tree}, base {self.base})",
            f"Review verdict: nothing needs changing (tree {self.tree})",
            f"Review verdict: nothing needs changing (tree {'1' * 40}, base {self.base})",
            f"Review verdict: nothing needs changing (tree {self.tree}, base {'1' * 40})",
        )
        for line in lines:
            with self.subTest(line=line):
                result = self.file_verdict(line)
                self.assertEqual(result.returncode, REFUSED)
                self.assertIn("review-gate: no review recorded", result.stderr)
                self.assertEqual(self.repo.records(), [])

    def test_a_dry_run_files_nothing(self):
        line = f"Review verdict: nothing needs changing (tree {self.tree}, base {self.base})"
        result = self.file_verdict(line, "--dry-run")
        self.assertIn("would record", result.stdout)
        self.assertEqual(self.repo.records(), [])


# git shows three lines of context around each change. A file made from LINES is
# long. If one change is near the top and another is near the bottom, neither
# change is in the context of the other.
LINES = [f"line {number}" for number in range(1, 31)]


def text(changes):
    """LINES with some lines replaced, by line number."""
    return "".join(changes.get(number, line) + "\n" for number, line in enumerate(LINES, start=1))


class CheckCommitTest(unittest.TestCase):
    def setUp(self):
        self.repo = Repo(self)
        self.tree = self.repo.staged_tree()

    def record_review(self):
        self.repo.review(self.tree, self.repo.git("rev-parse", "HEAD"))

    def check_commit(self):
        return gate("check-commit", cwd=self.repo.path).returncode

    def stacked(self):
        """A main with LINES in list.txt, and a change to its line 25 reviewed on that main."""
        self.repo.git("reset", "-q", "--hard")
        self.repo.stage("list.txt", text({}))
        self.repo.git("commit", "-q", "-m", "list")
        base = self.repo.git("rev-parse", "HEAD")
        self.repo.review(self.repo.stage("list.txt", text({25: "changed"})), base)
        self.repo.git("reset", "-q", "--hard")

    def test_refuses_an_unreviewed_tree(self):
        result = gate("check-commit", cwd=self.repo.path)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(self.tree, result.stderr)

    def test_passes_a_reviewed_tree(self):
        self.record_review()
        self.assertEqual(gate("check-commit", cwd=self.repo.path).returncode, 0)

    def test_passes_a_reviewed_change_committed_where_it_was_reviewed(self):
        self.stacked()
        self.repo.stage("list.txt", text({25: "changed"}))
        self.assertEqual(self.check_commit(), 0)

    def test_passes_when_nothing_is_staged(self):
        # A fresh clone of main has no review records. The test repository starts with no review records too.
        self.repo.git("reset", "-q", "--hard")
        self.assertEqual(self.check_commit(), 0)

    def test_a_file_that_is_changed_but_not_staged_does_not_matter(self):
        self.repo.git("reset", "-q", "--hard")
        (self.repo.path / "first.txt").write_text("changed")
        self.assertEqual(self.check_commit(), 0)
        self.repo.git("add", "first.txt")
        self.assertEqual(self.check_commit(), REFUSED)

    def test_an_empty_commit_does_not_get_unreviewed_work_past_the_push_check(self):
        self.repo.git("commit", "-q", "--no-verify", "-m", "unreviewed")
        self.assertEqual(self.check_commit(), 0)
        self.repo.git("commit", "-q", "--allow-empty", "-m", "empty")
        self.assertEqual(gate("check-push", cwd=self.repo.path).returncode, REFUSED)

    def test_an_amend_is_measured_from_head_and_the_refusal_names_the_way_round(self):
        self.stacked()
        self.repo.stage("list.txt", text({25: "changed"}))
        self.repo.git("commit", "-q", "-m", "change")
        # Someone stages another change and runs `git commit --amend`. HEAD is still the old commit when the hook runs.
        self.repo.stage("list.txt", text({25: "changed", 26: "unreviewed"}))
        result = gate("check-commit", cwd=self.repo.path)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("git reset --soft HEAD~1", result.stderr)

    def test_passes_the_same_change_replayed_on_a_newer_main(self):
        self.stacked()
        self.repo.stage("list.txt", text({2: "landed first"}))
        self.repo.git("commit", "-q", "-m", "landed first")
        self.repo.stage("list.txt", text({2: "landed first", 25: "changed"}))
        self.assertEqual(self.check_commit(), 0)

    def test_passes_the_same_change_after_main_changed_another_file(self):
        self.stacked()
        self.repo.commit("other")
        self.repo.stage("list.txt", text({25: "changed"}))
        self.assertEqual(self.check_commit(), 0)

    def test_refuses_a_rebuild_that_undoes_what_landed_first(self):
        self.stacked()
        self.repo.stage("list.txt", text({2: "landed first"}))
        self.repo.git("commit", "-q", "-m", "landed first")
        # The whole file as the change had it, copied over the newer main.
        self.repo.stage("list.txt", text({25: "changed"}))
        result = gate("check-commit", cwd=self.repo.path)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("does not match any reviewed change", result.stderr)

    def land(self, name, content):
        """After the review, commits another change to main."""
        self.repo.stage(name, content)
        self.repo.git("commit", "-q", "-m", "landed first")

    def land_protected_files(self, more=""):
        """Commits a copy of the real list from docs/process/protected-files.txt, with `more` at the end."""
        (self.repo.path / PROTECTED_FILES).parent.mkdir(parents=True)
        self.land(PROTECTED_FILES, (ROOT / PROTECTED_FILES).read_text() + more)

    def test_passes_a_reviewed_change_that_git_moved_to_a_main_with_a_new_neighboring_line(self):
        self.stacked()
        self.land("list.txt", text({23: "landed first"}))
        self.repo.stage("list.txt", text({23: "landed first", 25: "changed"}))
        self.assertEqual(self.check_commit(), 0)

    def test_refuses_the_reviewed_lines_in_another_place(self):
        # The functions `a` and `b` have the same lines. The reviewed change adds one line to `a`.
        body = "    one();\n    two();\n    three();\n    four();\n}\n"
        added = body.replace("    four();\n", "    check();\n    four();\n")
        moved = body.replace("one", "ONE")
        self.repo.git("reset", "-q", "--hard")
        self.land("code.rs", f"fn a() {{\n{body}fn b() {{\n{body}")
        base = self.repo.git("rev-parse", "HEAD")
        self.repo.review(self.repo.stage("code.rs", f"fn a() {{\n{added}fn b() {{\n{body}"), base)
        self.repo.git("reset", "-q", "--hard")
        self.land("code.rs", f"fn a() {{\n{moved}fn b() {{\n{moved}")
        in_b = added.replace("one", "ONE")
        self.repo.stage("code.rs", f"fn a() {{\n{moved}fn b() {{\n{in_b}")
        self.assertEqual(self.check_commit(), REFUSED)
        self.repo.stage("code.rs", f"fn a() {{\n{in_b}fn b() {{\n{moved}")
        self.assertEqual(self.check_commit(), 0)

    def test_refuses_a_moved_change_with_one_more_line(self):
        self.stacked()
        self.land("list.txt", text({23: "landed first"}))
        self.repo.stage("list.txt", text({5: "unreviewed", 23: "landed first", 25: "changed"}))
        self.assertEqual(self.check_commit(), REFUSED)

    def test_refuses_a_moved_change_that_replaces_a_line_from_main(self):
        self.stacked()
        self.land("list.txt", text({25: "landed first"}))
        self.repo.stage("list.txt", text({25: "changed"}))
        self.assertEqual(self.check_commit(), REFUSED)

    def test_refuses_a_change_if_git_finds_a_conflict(self):
        # Git reports a conflict if the two sides change lines that touch.
        self.stacked()
        self.land("list.txt", text({24: "landed first"}))
        self.repo.stage("list.txt", text({24: "landed first", 25: "changed"}))
        result = gate("check-commit", cwd=self.repo.path)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("does not match any reviewed change", result.stderr)

    def test_reports_an_error_from_git_while_it_moves_a_change(self):
        self.stacked()
        self.land("list.txt", text({23: "landed first"}))
        self.repo.stage("list.txt", text({23: "landed first", 25: "changed"}))
        old_git = self.repo.path / "old-git"
        old_git.mkdir()
        (old_git / "git").write_text(
            f'#!/bin/sh\n[ "$1" = merge-tree ] && exit 129\nexec "{shutil.which("git")}" "$@"\n'
        )
        (old_git / "git").chmod(0o755)
        result = gate("check-commit", cwd=self.repo.path, env={"PATH": f"{old_git}{os.pathsep}{os.environ['PATH']}"})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("review-gate: `git merge-tree` failed. The gate needs git 2.38 or later.", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_a_review_whose_files_git_deleted_does_not_stop_the_check(self):
        self.stacked()
        [record] = self.repo.record_files()
        record.write_text(json.dumps({**json.loads(record.read_text()), "tree": "1" * 40}))
        self.repo.stage("list.txt", text({5: "unreviewed"}))
        result = gate("check-commit", cwd=self.repo.path)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("does not match any reviewed change", result.stderr)

    def test_a_moved_change_to_a_file_that_is_not_protected_keeps_its_review(self):
        self.stacked()
        self.land_protected_files()
        self.land("list.txt", text({23: "landed first"}))
        self.repo.stage("list.txt", text({23: "landed first", 25: "changed"}))
        self.assertEqual(self.check_commit(), 0)

    def test_a_moved_change_to_a_protected_file_needs_a_new_review(self):
        self.stacked()
        self.land_protected_files("list.txt\n")
        self.land("list.txt", text({23: "landed first"}))
        base = self.repo.git("rev-parse", "HEAD")
        tree = self.repo.stage("list.txt", text({23: "landed first", 25: "changed"}))
        self.assertEqual(self.check_commit(), REFUSED)
        self.repo.review(tree, base)
        self.assertEqual(self.check_commit(), 0)

    def test_refuses_a_change_that_differs_only_in_whitespace(self):
        self.stacked()
        self.repo.stage("list.txt", text({25: "changed "}))
        self.assertEqual(self.check_commit(), REFUSED)

    def test_a_change_of_file_mode_is_part_of_the_change(self):
        self.stacked()
        self.repo.stage("list.txt", text({25: "changed"}))
        self.repo.git("update-index", "--chmod=+x", "list.txt")
        self.assertEqual(self.check_commit(), REFUSED)
        self.repo.review(self.repo.git("write-tree"), self.repo.git("rev-parse", "HEAD"))
        self.assertEqual(self.check_commit(), 0)
        self.repo.git("update-index", "--chmod=-x", "list.txt")
        self.assertEqual(self.check_commit(), 0)
        self.assertEqual(len(self.repo.record_files()), 2)

    def test_checks_the_first_commit_against_the_empty_tree(self):
        repo = Repo(self, first_commit=False)
        tree = repo.stage("first.txt", "first")
        self.assertEqual(gate("check-commit", cwd=repo.path).returncode, REFUSED)
        repo.review(tree, EMPTY_TREE)
        self.assertEqual(gate("check-commit", cwd=repo.path).returncode, 0)

    def test_a_worktree_shares_the_records(self):
        self.record_review()
        worktree = self.repo.folder / "worktree"
        self.repo.git("worktree", "add", "-q", str(worktree))
        shutil.copy(self.repo.path / "staged.txt", worktree / "staged.txt")
        run(["git", "add", "staged.txt"], worktree)
        self.assertEqual(gate("check-commit", cwd=worktree).returncode, 0)

    def test_runs_when_read_from_standard_input(self):
        result = run(["python3", "-", "check-commit"], self.repo.path, stdin=GATE.read_text())
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(self.tree, result.stderr)


class CheckPushTest(unittest.TestCase):
    def setUp(self):
        self.repo = Repo(self)
        self.head = self.repo.commit("second")

    def push_env(self, **refs):
        env = {key: value for key, value in os.environ.items() if not key.startswith("PRE_COMMIT_")}
        return {**env, "PRE_COMMIT_REMOTE_NAME": "origin", **refs}

    def check_push(self, **refs):
        return gate("check-push", cwd=self.repo.path, env=self.push_env(**refs))

    def record_change_of(self, commit):
        """Records a passing review of the change a commit makes to its first parent."""
        has_parent = run(["git", "rev-parse", "--verify", "--quiet", f"{commit}^"], self.repo.path).returncode == 0
        base = self.repo.git("rev-parse", f"{commit}^") if has_parent else EMPTY_TREE
        self.repo.review(self.repo.git("rev-parse", f"{commit}^{{tree}}"), base)

    def test_refuses_an_unreviewed_commit(self):
        result = self.check_push(PRE_COMMIT_FROM_REF=ZERO, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("second", result.stderr)

    def test_passes_reviewed_commits(self):
        self.record_change_of("HEAD~1")
        self.record_change_of("HEAD")
        result = self.check_push(PRE_COMMIT_FROM_REF=ZERO, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, 0, result.stderr)

    def stage_a_moved_change(self):
        """A reviewer passes a change to list.txt, and main then gets a line near the change. Stages the moved change."""
        self.repo.stage("list.txt", text({}))
        self.repo.git("commit", "-q", "-m", "list")
        self.repo.review(self.repo.stage("list.txt", text({25: "changed"})), self.repo.git("rev-parse", "HEAD"))
        self.repo.stage("list.txt", text({23: "landed first"}))
        self.repo.git("commit", "-q", "-m", "landed first")
        for commit in ("HEAD~3", "HEAD~2", "HEAD~1", "HEAD"):
            self.record_change_of(commit)
        self.repo.stage("list.txt", text({23: "landed first", 25: "changed"}))

    def test_passes_a_commit_that_git_moved_to_a_newer_main(self):
        self.stage_a_moved_change()
        self.repo.git("commit", "-q", "-m", "moved")
        self.assertEqual(self.check_push().returncode, 0)

    def test_passes_a_moved_commit_after_git_deleted_the_reviewed_files(self):
        self.stage_a_moved_change()
        self.assertEqual(gate("check-commit", cwd=self.repo.path).returncode, 0)
        self.repo.git("commit", "-q", "-m", "moved")
        self.repo.git("prune", "--expire=now")
        self.assertEqual(self.check_push().returncode, 0)

    def test_refuses_a_commit_whose_tree_was_reviewed_as_a_different_change(self):
        self.record_change_of("HEAD~1")
        # The same tree, reviewed as a change from the empty tree instead of from its parent.
        self.repo.review(self.repo.git("rev-parse", "HEAD^{tree}"), EMPTY_TREE)
        result = self.check_push(PRE_COMMIT_FROM_REF=ZERO, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("second", result.stderr)

    def test_passes_commits_already_on_another_remote(self):
        other = self.repo.folder / "other.git"
        run(["git", "init", "-q", "--bare", str(other)], self.repo.folder)
        self.repo.git("remote", "add", "other", str(other))
        self.repo.git("push", "-q", "other", "main")
        result = self.check_push(PRE_COMMIT_FROM_REF=ZERO, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_checks_only_commits_after_the_remote_tip(self):
        self.record_change_of("HEAD")
        first = self.repo.git("rev-parse", "HEAD~1")
        result = self.check_push(PRE_COMMIT_FROM_REF=first, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_handles_a_remote_tip_that_was_never_fetched(self):
        unknown = "1" * 40
        result = self.check_push(PRE_COMMIT_FROM_REF=unknown, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("second", result.stderr)

    def test_checks_every_local_branch_not_only_the_first_ref(self):
        # pre-commit names only the first ref of a push with new commits.
        self.record_change_of("HEAD~1")
        self.record_change_of("HEAD")
        self.repo.git("checkout", "-q", "-b", "feature")
        self.repo.commit("unreviewed")
        self.repo.git("checkout", "-q", "main")
        result = self.check_push(PRE_COMMIT_FROM_REF=ZERO, PRE_COMMIT_TO_REF=self.head)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("unreviewed", result.stderr)

    @unittest.skipUnless(shutil.which("pre-commit"), "needs the pre-commit framework")
    def test_a_real_pre_push_hook_checks_both_refs_of_a_push(self):
        remote = self.repo.folder / "remote.git"
        run(["git", "init", "-q", "--bare", str(remote)], self.repo.folder)
        self.repo.git("remote", "add", "origin", str(remote))
        self.repo.copy_gate()
        entry = shlex.join(["sh", "-c", load_callers_test().LOADER, "."]) + " check-push"
        config = "repos:\n  - repo: local\n    hooks:\n      - id: review-gate-push\n        name: gate\n"
        config += f"        entry: {entry}\n        language: system\n        pass_filenames: false\n"
        config += "        always_run: true\n        stages: [pre-push]\n"
        (self.repo.path / ".pre-commit-config.yaml").write_text(config)
        self.repo.git("add", ".pre-commit-config.yaml")
        self.repo.git("commit", "-q", "-m", "gate")
        env = {**os.environ, "PRE_COMMIT_HOME": str(self.repo.folder / "pre-commit-home")}
        self.repo.git("checkout", "-q", "-b", "feature")
        self.repo.commit("unreviewed")
        self.repo.git("checkout", "-q", "main")
        for commit in ("HEAD~2", "HEAD~1", "HEAD"):
            self.record_change_of(commit)
        run(["pre-commit", "install", "--hook-type", "pre-push"], self.repo.path, env=env)
        result = run(["git", "push", "origin", "main", "feature"], self.repo.path, env=env, agent=True)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("unreviewed", result.stdout + result.stderr)

    def test_checks_a_push_that_includes_the_first_commit(self):
        # pre-commit sets only the branch, not the refs, when the push holds the root commit.
        result = self.check_push(PRE_COMMIT_LOCAL_BRANCH="refs/heads/main")
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn("first", result.stderr)


class WrapperTest(unittest.TestCase):
    def setUp(self):
        self.repo = Repo(self)

    def commit_gate(self, gate_text=None):
        self.repo.copy_gate()
        if gate_text is not None:
            (self.repo.path / "scripts" / "review-gate.py").write_text(gate_text)
            self.repo.git("add", "scripts")
        self.repo.git("commit", "-q", "-m", "gate")

    def test_runs_the_committed_gate_not_the_working_copy(self):
        self.commit_gate()
        (self.repo.path / "scripts" / "review-gate.py").write_text("raise SystemExit('broken working copy')\n")
        tree = self.repo.staged_tree()
        result = self.repo.wrapper("check-commit")
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(f"tree {tree}", result.stderr)

    def test_runs_the_staged_gate_before_one_is_committed(self):
        self.repo.copy_gate()
        tree = self.repo.git("write-tree")
        result = self.repo.wrapper("check-commit")
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(f"tree {tree}", result.stderr)

    def test_a_person_commits_and_pushes_unchecked(self):
        self.commit_gate()
        self.repo.stage("unreviewed.txt", "x\n")
        for check in ("check-commit", "check-push"):
            with self.subTest(check=check):
                self.assertEqual(self.repo.wrapper(check).returncode, REFUSED)
                self.assertEqual(self.repo.wrapper(check, agent=False).returncode, 0)
        self.assertEqual(run(hook_command(".", "check-commit"), self.repo.path).returncode, 0)

    def test_refuses_when_there_is_no_gate_to_run(self):
        (self.repo.path / "scripts").mkdir()
        shutil.copy(WRAPPER, self.repo.path / "scripts" / "run-review-gate.sh")
        result = self.repo.wrapper("check-commit")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("review-gate", result.stderr)

    def test_passes_the_guard_decision_through(self):
        self.commit_gate()
        result = self.repo.wrapper("guard", stdin=guard_event({"command": "git commit --no-verify"}))
        self.assertTrue(denied(result))
        self.assertFalse(denied(self.repo.wrapper("guard", stdin=guard_event({"command": "ls"}))))

    def test_a_crashing_guard_refuses_only_commit_and_push(self):
        self.commit_gate("raise SystemExit('crashed')\n")
        for command in ("git commit -m x", "git push origin main", 'git -C "/a b" commit -m x'):
            with self.subTest(command=command):
                result = self.repo.wrapper("guard", stdin=guard_event({"command": command}))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertTrue(denied(result))
        for command in ("ls", "cargo test", "git status"):
            with self.subTest(command=command):
                result = self.repo.wrapper("guard", stdin=guard_event({"command": command}))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertFalse(denied(result))

    def test_a_missing_guard_refuses_only_commit_and_push(self):
        (self.repo.path / "scripts").mkdir()
        shutil.copy(WRAPPER, self.repo.path / "scripts" / "run-review-gate.sh")
        self.assertTrue(denied(self.repo.wrapper("guard", stdin=guard_event({"command": "git commit -m x"}))))
        self.assertFalse(denied(self.repo.wrapper("guard", stdin=guard_event({"command": "ls"}))))

    def wrapper_in_working_copy(self, text):
        (self.repo.path / "scripts" / "run-review-gate.sh").write_text(text)

    def test_the_commit_hook_ignores_a_tampered_working_copy_wrapper(self):
        self.commit_gate()
        self.wrapper_in_working_copy("exit 0\n")
        tree = self.repo.staged_tree()
        result = run(hook_command(".", "check-commit"), self.repo.path, agent=True)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(f"tree {tree}", result.stderr)

    def test_the_commit_hook_runs_the_staged_wrapper_before_one_is_committed(self):
        self.repo.copy_gate()
        tree = self.repo.git("write-tree")
        result = run(hook_command(".", "check-commit"), self.repo.path, agent=True)
        self.assertEqual(result.returncode, REFUSED)
        self.assertIn(f"tree {tree}", result.stderr)

    def test_the_commit_hook_refuses_when_there_is_no_wrapper(self):
        self.assertNotEqual(run(hook_command(".", "check-commit"), self.repo.path, agent=True).returncode, 0)

    def test_the_settings_guard_hook_survives_a_broken_working_copy_wrapper(self):
        settings = json.loads((ROOT / ".claude" / "settings.json").read_text(encoding="utf-8"))
        hook = settings["hooks"]["PreToolUse"][0]["hooks"][0]["command"]
        env = {**os.environ, "CLAUDE_PROJECT_DIR": str(self.repo.path)}
        self.commit_gate()
        for broken in ("if then fi (\n", "exit 0\n"):
            self.wrapper_in_working_copy(broken)
            for command, refused in (("ls", False), ("git commit --no-verify", True)):
                with self.subTest(broken=broken, command=command):
                    result = run(
                        ["sh", "-c", hook], self.repo.folder, guard_event({"command": command}), env, agent=True
                    )
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertEqual(denied(result), refused)


if __name__ == "__main__":
    unittest.main()
