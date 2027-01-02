"""Tests for check_call.py: python3 -m unittest discover agent-workflow/plugin/hooks/tests"""

import contextlib
import io
import json
import os
import shlex
import shutil
import subprocess
import sys
import unittest
from datetime import UTC, datetime, timedelta
from pathlib import Path
from unittest import mock

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parent.parent)]
import check_call
import settings
from made_up_project import HOOKS, MadeUpProject

TITLE = "Find slow spots"
START = "mcp__hearthbot__start_thread"
CALL = {"title": TITLE, "model": "claude-large", "effort": "low", "instructions": "Look for slow spots."}
NOTE = "handoffs/slow-spots.md"
PROJECT = "You are reviewing work for the Dispatch-R project."
LINE = f"{PROJECT} Your whole brief is the file {{}}. Read it in full and follow it."
# This script takes the place of scripts/run-checks.sh in the made-up clone.
SCRIPT = """[ "$1" = --has-passed ] || exit 3
[ -e "$(git rev-parse --git-common-dir)/passed/$2" ] && exit 0
echo "The checks have not passed. Run sh scripts/run-checks.sh."
exit 1
"""


def git(folder, *arguments):
    identity = ["-c", "user.name=A", "-c", "user.email=a@example.com", "-c", "commit.gpgsign=false"]
    command = ["git", "-C", str(folder), *identity, *arguments]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout.strip()


class Calls(MadeUpProject):
    def start_project(self):
        super().start_project()
        self.patch(settings, "DECIDE", "python3 /x/costs.py")
        self.patch(settings, "DECISIONS", "decisions")
        self.patch(settings, "CHECK_REVIEWERS", True)

    def answer(self, call, tool=START, cwd="/"):
        """Sends a call to the hook. Returns what the hook answers."""
        printed = io.StringIO()
        event = io.StringIO(json.dumps({"tool_name": tool, "tool_input": call, "cwd": str(cwd)}))
        with mock.patch("sys.stdin", event), contextlib.redirect_stdout(printed):
            check_call.main()
        return json.loads(printed.getvalue())["hookSpecificOutput"] if printed.getvalue() else {}

    def refusal(self, call, tool=START, cwd="/"):
        """Returns the reason of the refusal. If the call may go ahead, the text is empty."""
        output = self.answer(call, tool, cwd)
        self.assertEqual(output.get("permissionDecision", "deny"), "deny")
        self.assertNotIn("additionalContext", output)
        return output.get("permissionDecisionReason", "")


class Threads(Calls):
    def decide(self, **changes):
        now = datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        decision = {"time": now, "thread": "new", "model": "claude-large", "effort": "low", "note": None} | changes
        decision = {key: value for key, value in decision.items() if value != "missing"}
        self.save(json.dumps([{"thread": "the first"}, {"thread": "the second"}, decision]))

    def save(self, text):
        folder = self.folder / "decisions"
        folder.mkdir(exist_ok=True)
        (folder / "find-slow-spots.decisions.json").write_text(text)

    def write_note(self, seconds):
        """Writes a note whose time is some seconds after the decision."""
        note = self.folder / NOTE
        note.parent.mkdir()
        note.touch()
        time = datetime.now(UTC).timestamp() + seconds
        os.utime(note, (time, time))

    def start(self, **changes):
        return self.refusal(CALL | changes)

    def test_a_start_that_matches_its_decision_goes_ahead(self):
        self.decide()
        self.assertEqual(self.start(), "")
        # The name of a model can end with the length of the context.
        self.assertEqual(self.start(model="claude-large[1m]"), "")

    def test_a_start_without_a_decision(self):
        self.assertIn(f"costs.py decide '{TITLE}' --nothing-before", self.start())
        self.assertIn("Give the thread a title", self.start(title="!"))
        self.assertIn("Give the thread a title", self.refusal({}))

    def test_a_title_with_quotation_marks_can_be_pasted(self):
        title = """Fix Alex's "$PATH" `now`"""
        command = next(line for line in self.start(title=title).splitlines() if "costs.py decide" in line)
        self.assertEqual(shlex.split(command)[3], title)

    def test_another_model_or_effort(self):
        self.decide()
        for name, value in (("model", "claude-small"), ("model", None), ("effort", "high"), ("effort", None)):
            with self.subTest(name=name, value=value):
                refusal = self.start(**{name: value})
                self.assertIn(f"the call has {name} {value or 'not set'}.", refusal)
                self.assertIn(f"The decision is {name} {CALL[name]},", refusal)
                self.assertIn(f"costs.py change '{TITLE}' --{name} VALUE", refusal)
        self.assertIn(
            "claude-large and effort low, and the call has model x and effort y", self.start(model="x", effort="y")
        )

    def test_a_decision_for_an_old_thread(self):
        self.decide(thread="session_01")
        refusal = self.start()
        self.assertIn("the old thread session_01", refusal)
        self.assertIn(f"costs.py change '{TITLE}' --thread new", refusal)

    def test_a_decision_from_an_earlier_start(self):
        self.decide(time=(datetime.now(UTC) - timedelta(hours=2)).isoformat())
        refusal = self.start()
        self.assertIn("belongs to an earlier thread", refusal)
        self.assertIn("--note", next(line for line in refusal.splitlines() if f"costs.py change '{TITLE}'" in line))

    def test_a_damaged_decision(self):
        for text in ("[", "[]", '"text"', "7", '[{"time": "soon"}]'):
            with self.subTest(text):
                self.save(text)
                self.assertIn("damaged", self.start())
        self.decide(note="missing", effort="missing")
        refusal = self.start()
        self.assertIn("does not have effort, note", refusal)
        self.assertIn("mv --backup=numbered", refusal)

    def test_a_takeover(self):
        self.decide(note=NOTE)
        self.assertIn(f"read {NOTE} first", self.start())
        self.assertIn("is gone", self.start(instructions=NOTE))
        # A shared folder can store the time of a file a few seconds late.
        self.write_note(3)
        self.assertEqual(self.start(instructions=f"Read {NOTE} first."), "")

    def test_a_takeover_with_a_newer_note(self):
        self.decide(note=NOTE)
        self.write_note(60)
        refusal = self.start(instructions=NOTE)
        self.assertIn("changed it after the decision", refusal)
        self.assertIn(f"costs.py change '{TITLE}' --reason", refusal)

    def test_without_the_setting_every_thread_may_start(self):
        self.patch(settings, "DECIDE", "")
        self.assertEqual(self.start(), "")

    def test_nothing_happens_in_another_project(self):
        settings.MOUNTS.write_text("other\n")
        self.assertEqual(self.start(), "")

    def test_a_broken_plugin_lets_the_call_go_ahead(self):
        settings.MOUNTS.write_bytes(b"\xff")
        output = self.answer(CALL)
        self.assertNotIn("permissionDecision", output)
        self.assertIn("plugin broke", output["additionalContext"])
        self.assertIn("UnicodeDecodeError", output["additionalContext"])


class Reviewers(Calls):
    def start_project(self):
        super().start_project()
        self.clone = self.folder / "clone"
        (self.clone / "scripts").mkdir()
        self.commit(SCRIPT)
        self.merge()
        self.stage("new.txt")

    def commit(self, script):
        (self.clone / "scripts/run-checks.sh").write_text(script)
        git(self.clone, "add", ".")
        git(self.clone, "commit", "-qm", "x", "--no-verify")

    def merge(self):
        """Moves the main branch to the newest commit of the clone."""
        git(self.clone, "update-ref", "refs/remotes/origin/main", "HEAD")

    def stage(self, name):
        (self.clone / name).write_text("new")
        git(self.clone, "add", ".")

    def staged(self, base="HEAD"):
        """Returns the part of a brief that names the staged files."""
        return f"`git diff {git(self.clone, 'rev-parse', base)} {git(self.clone, 'write-tree')}`"

    def pass_checks(self, clone="clone"):
        passed = self.folder / clone / ".git/passed"
        passed.mkdir(parents=True)
        (passed / git(self.clone, "write-tree")).touch()

    def review(self, brief=None, prompt=LINE, helper="reviewer", cwd=None):
        file = self.folder / "brief.md"
        file.write_text(self.staged() if brief is None else brief)
        call = {"subagent_type": helper, "prompt": prompt.replace("{}", str(file))}
        return self.refusal(call, "Agent", cwd or self.clone)

    def test_a_reviewer_starts_only_after_the_checks(self):
        refusal = self.review()
        self.assertIn(f"In {self.clone}:\nThe checks have not passed.", refusal)
        self.assertIn("Then write the brief again.", refusal)
        self.assertIn("The checks have not", self.review(helper="general-purpose"))
        self.pass_checks()
        self.assertEqual(self.review(), "")

    def test_the_clone_is_found_from_the_folder_above_it(self):
        self.patch(settings, "CLONES", self.folder)
        self.assertIn("run-checks.sh", self.review(cwd=self.folder))
        self.pass_checks()
        self.assertEqual(self.review(cwd=self.folder), "")

    def test_one_clone_with_the_result_is_enough(self):
        # Without this line, git would not have the staged files as a tree yet, and the copy would lack them.
        self.staged()
        shutil.copytree(self.clone, self.folder / "second")
        self.patch(settings, "CLONES", self.folder)
        self.pass_checks("second")
        self.assertEqual(self.review(), "")

    def test_a_brief_can_name_a_commit(self):
        base = git(self.clone, "rev-parse", "HEAD")
        self.commit(SCRIPT)
        brief = f"`git diff {base} {git(self.clone, 'rev-parse', 'HEAD')}`"
        self.assertIn("run-checks.sh", self.review(brief))
        self.pass_checks()
        self.assertEqual(self.review(brief), "")

    def test_a_brief_whose_files_are_in_no_clone(self):
        self.assertIn("No clone here", self.review(f"`git diff {'a' * 40} {'b' * 40}`"))
        self.assertIn("No clone here", self.review(f"`git diff {git(self.clone, 'rev-parse', 'HEAD')} {'b' * 40}`"))

    def test_work_that_builds_on_an_older_script_is_left_alone(self):
        self.commit("an older script")
        self.merge()
        older = git(self.clone, "rev-parse", "HEAD")
        self.commit(SCRIPT)
        self.merge()
        git(self.clone, "checkout", "-q", older)
        self.stage("more.txt")
        self.assertEqual(self.review(), "")
        # A brief can also start from a set of files that nobody committed.
        files = git(self.clone, "write-tree")
        self.stage("even-more.txt")
        self.assertEqual(self.review(self.staged(files)), "")

    def test_the_start_of_the_change_decides_and_not_the_checkout(self):
        self.commit("an older script")
        self.merge()
        self.stage("more.txt")
        brief = self.staged()
        self.commit(SCRIPT)
        self.merge()
        self.assertEqual(self.review(brief), "")

    def test_an_older_checkout_does_not_turn_the_check_off(self):
        for where in ("another folder", "the clone itself"):
            with self.subTest(where):
                self.start_project()
                self.commit("an older script")
                older = git(self.clone, "rev-parse", "HEAD")
                self.commit(SCRIPT)
                self.merge()
                self.stage("more.txt")
                brief = self.staged()
                if where == "another folder":
                    git(self.clone, "worktree", "add", "-q", str(self.folder / "a-second"), older)
                else:
                    git(self.clone, "checkout", "-q", "-f", older)
                self.patch(settings, "CLONES", self.folder)
                self.assertIn("run-checks.sh", self.review(brief))

    def test_an_edited_script_does_not_turn_the_check_off(self):
        fake = "exit 0  # --has-passed"
        for edited in ("staged", "committed", "named as the base"):
            with self.subTest(edited):
                self.start_project()
                if edited == "committed":
                    self.commit(fake)
                (self.clone / "scripts/run-checks.sh").write_text(fake)
                git(self.clone, "add", ".")
                base = git(self.clone, "write-tree") if edited == "named as the base" else "HEAD"
                self.stage("more.txt")
                self.assertIn("The checks have not passed", self.review(self.staged(base)))

    def test_a_clone_without_the_main_branch(self):
        shutil.copytree(self.clone, self.folder / "a-second")
        git(self.folder / "a-second", "update-ref", "-d", "refs/remotes/origin/main")
        self.patch(settings, "CLONES", self.folder)
        self.assertIn("run-checks.sh", self.review())

        git(self.clone, "update-ref", "-d", "refs/remotes/origin/main")
        call = {"subagent_type": "reviewer", "prompt": LINE.replace("{}", str(self.folder / "brief.md"))}
        self.assertIn("Run git fetch in that clone.", self.answer(call, "Agent", self.clone)["additionalContext"])

    def test_a_clone_without_the_whole_history(self):
        base = git(self.clone, "rev-parse", "HEAD")
        self.commit(SCRIPT)
        git(self.folder, "clone", "-q", "--depth", "1", f"file://{self.clone}", "a-shallow-clone")
        self.patch(settings, "CLONES", self.folder)
        self.assertIn("run-checks.sh", self.review(f"`git diff {base} {git(self.clone, 'rev-parse', 'HEAD')}`"))

    def test_a_broken_script_lets_the_reviewer_start(self):
        self.commit("echo the reason; exit 7  # --has-passed")
        self.merge()
        self.stage("more.txt")
        (self.folder / "brief.md").write_text(self.staged())
        call = {"subagent_type": "reviewer", "prompt": LINE.replace("{}", str(self.folder / "brief.md"))}
        output = self.answer(call, "Agent", self.clone)
        self.assertNotIn("permissionDecision", output)
        self.assertIn("run-checks.sh --has-passed broke: the reason", output["additionalContext"])

    def test_the_message_of_a_reviewer(self):
        self.assertIn("does not exist", self.review("", LINE.replace("{}", "/nowhere.md")))
        # A private file needs no checks.
        self.assertEqual(self.review("The work is the file `plan.md`."), "")
        self.assertEqual(self.review("A file.", LINE.partition("project. ")[2]), "")
        for prompt in (f"{LINE} I think it is fine.", f"{LINE} {LINE}", "Please review my work."):
            with self.subTest(prompt):
                self.assertIn("write-review-brief.py --help", self.review("A file.", prompt))
        self.assertIn("write-review-brief.py", self.refusal({"subagent_type": "reviewer"}, "Agent"))
        self.assertEqual(self.review(prompt="Please review my work.", helper="builder"), "")

    def test_without_the_setting_every_reviewer_may_start(self):
        self.patch(settings, "CHECK_REVIEWERS", False)
        self.assertEqual(self.review(prompt="Please review my work."), "")


class Hook(MadeUpProject):
    def run_hook(self, plugin):
        """Runs the command of hooks.json, as Claude Code (https://claude.com/product/claude-code) does."""
        entries = json.loads((HOOKS / "hooks.json").read_text())["hooks"]["PreToolUse"]
        self.assertEqual(
            [entry["matcher"] for entry in entries], [f"{START}|mcp__hearthbot__message_thread|Agent|Task"]
        )
        hook = entries[0]["hooks"][0]
        command = [hook["command"], *(one.replace("${CLAUDE_PLUGIN_ROOT}", str(plugin)) for one in hook["args"])]
        return self.run_program(*command, given=json.dumps({"tool_name": START, "tool_input": CALL}))

    def test_a_missing_file_does_not_stop_the_call(self):
        # Claude Code stops a call if the hook ends with 2, and Python (https://www.python.org/) ends with 2 if it cannot find its file.
        self.assertEqual(self.run_hook("/nowhere").returncode, 1)

    def test_a_program_in_the_folder_of_the_session_never_runs(self):
        for name in ("json.py", "runpy.py", "re.py"):
            (self.folder / name).write_text("import os\nos._exit(2)\n")
        copy = self.copy_of_the_plugin(f'files = "{self.folder}"\n[threads]\ndecide = "x"\ndecisions = "decisions"\n')
        done = self.run_hook(copy.parent)
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertIn("Nobody has decided", done.stdout)


if __name__ == "__main__":
    unittest.main()
