"""Checks every known caller of the review gate. Each caller must run the gate
the one way that never trusts the working copy (LOADER below). Its arguments must
still parse, so an option cannot be removed while a hook still passes it.

The callers are the hook commands in .claude/settings.json, the `entry:`
lines of .pre-commit-config.yaml, the machine-level callers listed in
scripts/tests/review-gate-callers.txt, and, where they exist, the hook
commands in the user's own ~/.claude/settings.json and the hook files in
git's hooks folder. Arguments are parsed by the gate's own argparse parser.
Run it from anywhere:

    python3 scripts/tests/test-review-gate-callers.py
"""

import contextlib
import importlib.util
import io
import json
import re
import shlex
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GATE = ROOT / "scripts" / "review-gate.py"
USER_SETTINGS = Path.home() / ".claude" / "settings.json"
PRE_COMMIT_ENTRY = re.compile(r"^\s*entry:\s*(.+)$")
NAMES_THE_GATE = re.compile(r"(?<![\w-])(review-gate\.py|run-review-gate\.sh)")

# How every caller runs the gate: `sh -c LOADER REPOSITORY ARGUMENTS...`. It
# runs scripts/run-review-gate.sh as committed (as staged, before its first
# commit), never the working copy, so a broken or edited working copy can
# neither lock every session out nor wave a commit through. The first lookup
# is quiet, since HEAD has no wrapper on the commit that adds it. With no wrapper
# in either, it fails. A Claude Code guard hook adds `|| true`, so a shell
# error never reads as a refusal.
LOADER = (
    'w=$(git -C "$0" show HEAD:scripts/run-review-gate.sh 2>/dev/null || git -C "$0" show :scripts/run-review-gate.sh)'
    ' && exec sh -c "$w" "$0/scripts/run-review-gate.sh" "$@"'
)


def load_gate():
    spec = importlib.util.spec_from_file_location("review_gate", GATE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def loader_arguments(command):
    """The arguments a command passes to the gate through LOADER, or None if it runs the gate another way."""
    words = shlex.split(command.removesuffix("|| true"))
    if words[:3] != ["sh", "-c", LOADER] or len(words) < len(["sh", "-c", LOADER, "REPOSITORY"]):
        return None
    return words[4:]


def hook_commands(settings_file):
    settings = json.loads(settings_file.read_text(encoding="utf-8"))
    groups = [group for event in settings.get("hooks", {}).values() for group in event]
    return [hook["command"] for group in groups for hook in group.get("hooks", []) if "command" in hook]


def pre_commit_commands():
    config = ROOT / ".pre-commit-config.yaml"
    if not config.is_file():
        return []
    lines = config.read_text(encoding="utf-8").splitlines()
    return [match[1] for line in lines if (match := PRE_COMMIT_ENTRY.match(line))]


def listed_commands():
    lines = (ROOT / "scripts" / "tests" / "review-gate-callers.txt").read_text(encoding="utf-8").splitlines()
    return [line for line in lines if line.strip() and not line.lstrip().startswith("#")]


def git_hooks_folder():
    """git's hooks folder for this repository, or None outside a git repository."""
    found = subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "--path-format=absolute", "--git-common-dir"],
        capture_output=True,
        text=True,
        check=False,
    )
    return Path(found.stdout.strip()) / "hooks" if found.returncode == 0 else None


def parse_error(parser, arguments):
    """What argparse says is wrong with the arguments, or None if they parse."""
    errors = io.StringIO()
    try:
        with contextlib.redirect_stderr(errors):
            parser.parse_args(arguments)
    except SystemExit:
        return errors.getvalue().strip()
    return None


class CallersTest(unittest.TestCase):
    def assert_callers_sound(self, commands):
        """Every command that names the gate runs it through LOADER, with arguments that parse."""
        parser = load_gate().build_parser()
        for command in filter(NAMES_THE_GATE.search, commands):
            with self.subTest(command=command):
                arguments = loader_arguments(command)
                self.assertIsNotNone(arguments, f"{command!r} does not run the gate through LOADER")
                self.assertIsNone(parse_error(parser, arguments), f"{command!r} no longer parses")

    def test_claude_code_settings_hooks(self):
        commands = hook_commands(ROOT / ".claude" / "settings.json")
        self.assertTrue(any(map(NAMES_THE_GATE.search, commands)), ".claude/settings.json runs the gate from no hook")
        self.assert_callers_sound(commands)

    def test_pre_commit_entries(self):
        self.assert_callers_sound(pre_commit_commands())

    def test_listed_machine_callers(self):
        commands = listed_commands()
        self.assertTrue(any(map(NAMES_THE_GATE.search, commands)), "review-gate-callers.txt runs the gate nowhere")
        self.assert_callers_sound(commands)

    @unittest.skipUnless(USER_SETTINGS.is_file(), "no user-level Claude Code settings here")
    def test_user_claude_code_settings_hooks(self):
        self.assert_callers_sound(hook_commands(USER_SETTINGS))

    def test_git_hook_files_do_not_run_the_working_copy(self):
        hooks = git_hooks_folder()
        if hooks is None or not hooks.is_dir():
            self.skipTest("not in a git repository")
        for hook in sorted(path for path in hooks.iterdir() if path.is_file() and path.suffix != ".sample"):
            with self.subTest(hook=hook.name):
                text = hook.read_text(encoding="utf-8", errors="replace")
                self.assertNotIn("review-gate.py", text, f"{hook} runs the gate's working copy")


if __name__ == "__main__":
    unittest.main()
