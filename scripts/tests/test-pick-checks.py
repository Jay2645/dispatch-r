#!/usr/bin/env python3
"""Tests scripts/pick-checks.py and the jobs in ci.yml that wait for its answer.

To run the tests from the repository root:

    pip install -r tools/requirements-dev.txt
    python3 scripts/tests/test-pick-checks.py

The first tests use made-up crates, and the last ones read this repository. The
last ones look for a job on GitHub (https://github.com/) that uses a file and would
not run after a change to that file. Another test does the same for the tests of our
scripts.
"""

import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path, PurePosixPath

from files_in_tests import files_read_by, python_paths, shell_paths
from github_workflow import jobs_after, read_yaml


def load(script):
    spec = importlib.util.spec_from_file_location(script.stem.replace("-", "_"), script)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/pick-checks.py"
pick_checks = load(SCRIPT)
compare_without_comments = load(ROOT / "scripts/compare-without-comments.py")

# If a git hook runs these tests, variables such as GIT_DIR point the script at this
# repository, so the tests remove them.
ENVIRONMENT = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
EVERY_CHECK = set(pick_checks.CHECKS)

# The made-up crate `omrif` is in neither the page nor the server. The page needs
# `dispatchrr-core` through `dispatchrr-equipment`. Only the tests of
# `dispatchrr-equipment` use `railroad-names`.
USES = {
    "dispatchrr-web": [("dispatchrr-equipment", None), ("dioxus", None)],
    "dispatchrr-server": [("dispatchrr-equipment", None), ("omrif", "dev"), ("page-builder", "build")],
    "dispatchrr-equipment": [("dispatchrr-core", None), ("railroad-names", "dev")],
    "dispatchrr-inventory": [],
    "dispatchrr-core": [],
    "railroad-names": [("words", None), ("sorter", "dev")],
    "words": [],
    "sorter": [],
    "page-builder": [],
    "alias-search": [],
    "jmri-records": [],
    "omrif": [],
}
BENCHMARKS = {"jmri-records", "alias-search", "dispatchrr-equipment"}
METADATA = {
    "workspace_root": "/clone",
    "packages": [
        {
            "name": name,
            "manifest_path": f"/clone/crates/{name}/Cargo.toml",
            "dependencies": [{"name": used, "kind": kind} for used, kind in uses],
            "targets": [{"kind": ["lib"]}, {"kind": ["bench"]}] if name in BENCHMARKS else [{"kind": ["lib"]}],
        }
        for name, uses in USES.items()
    ],
}
RUST = {"rust-steps", "oldest-rust", "rust-version-not-too-high", "windows", "coverage"}
CODE = RUST | {"tools-lint", "mutants-diff"}
# Each row has a file and the checks that a change to the file has to start.
CASES = [
    ("crates/dispatchrr-core/src/lib.rs", CODE | {"web-page-build", "container", "speed"}),
    ("crates/dispatchrr-web/src/main.rs", CODE | {"web-page-build", "container"}),
    ("crates/dispatchrr-server/src/main.rs", CODE | {"container"}),
    ("crates/page-builder/src/lib.rs", CODE | {"container"}),
    ("crates/jmri-records/src/cars.rs", CODE | {"speed"}),
    ("crates/omrif/src/plan.rs", CODE),
    ("crates/railroad-names/src/lib.rs", CODE | {"speed"}),
    ("crates/words/src/lib.rs", CODE | {"speed"}),
    ("crates/sorter/src/lib.rs", CODE),
    ("crates/dispatchrr-core/tests/id.rs", RUST | {"tools-lint"}),
    ("crates/dispatchrr-core/examples/show.rs", RUST | {"tools-lint"}),
    ("crates/alias-search/benches/search.rs", RUST | {"tools-lint", "speed"}),
    ("crates/dispatchrr-core/tests/made-up.json", RUST | {"tools-lint", "web-page-build", "container", "speed"}),
    ("crates/dispatchrr-web/src/page.css", RUST | {"tools-lint", "web-page-build", "container"}),
    ("crates/omrif/Cargo.toml", RUST | {"tools-lint", "advisories"}),
    ("crates/omrif/README.md", {"rust-steps", "oldest-rust"}),
    ("crates/deleted-crate/src/lib.rs", EVERY_CHECK),
    ("Cargo.lock", RUST | {"advisories", "container", "web-page-build", "speed"}),
    ("rust-toolchain.toml", RUST | {"advisories", "container", "web-page-build", "speed"}),
    ("clippy.toml", {"rust-steps"}),
    ("deny.toml", {"rust-steps", "advisories"}),
    ("Dockerfile", {"container"}),
    ("docs/install.md", RUST | {"container", "speed"}),
    ("docs/design/ux-foundation.md", {"web-page-build"}),
    ("tools/screen-check/check.py", {"web-page-build", "tools-lint"}),
    ("tools/screen-check/tests/test_words.py", {"tools-lint"}),
    ("tools/bench-limits/at_most.rs", RUST | {"speed", "tools-lint"}),
    ("scripts/check-roadmap.py", {"tools-lint"}),
    ("scripts/tests/test-review-gate.py", {"tools-lint"}),
    ("scripts/comment-density/README.md", {"rust-steps", "tools-lint"}),
    (".github/workflows/ci.yml", EVERY_CHECK),
    (
        "scripts/pick-checks.py",
        EVERY_CHECK - {"advisories", "container", "mutants-diff", "rust-version-not-too-high", "windows"},
    ),
    (
        "scripts/check-opened-files.py",
        EVERY_CHECK - {"advisories", "container", "mutants-diff", "rust-version-not-too-high", "windows"},
    ),
    (".github/workflows/risk.yml", {"workflows", "tools-lint"}),
    (".pre-commit-config.yaml", set()),
    (".vale/DispatchR/OldBehavior.yml", set()),
    ("a-new-file.toml", EVERY_CHECK),
    ("new-folder/page.md", EVERY_CHECK),
    ("docs/VISION.md", set()),
    ("README.md", set()),
    ("agent-workflow/plugin/README.md", set()),
    ("_typos.toml", set()),
    (".gitignore", set()),
    (".gitmodules", set()),
    (".editorconfig", {"tools-lint"}),
    ("LICENSE-MIT", set()),
]


def answers(text):
    """Returns the checks that have to run."""
    lines = dict(line.split("=") for line in text.splitlines())
    names = {f"skip_{check.replace('-', '_')}": check for check in EVERY_CHECK}
    if set(lines) != set(names) or not set(lines.values()) <= {"true", "false"}:
        raise ValueError(f"The script printed: {text}")

    return {names[line] for line, value in lines.items() if value == "false"}


class Files(unittest.TestCase):
    def test_each_file_starts_the_checks_that_read_it(self):
        crates = pick_checks.Crates(pick_checks.read_json(json.dumps(METADATA)))
        for file, checks in CASES:
            with self.subTest(file=file):
                self.assertEqual(set(pick_checks.checks_for(file, crates)), checks)

    def test_every_check_runs_if_cargo_lists_no_crates(self):
        self.assertEqual(set(pick_checks.checks_for("crates/omrif/src/plan.rs", None)), EVERY_CHECK)


@unittest.skipIf(os.name == "nt", "the pretend cargo is a shell script")
class Changes(unittest.TestCase):
    """Each test runs the script in a throwaway repository with a pretend `cargo`."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        top = Path(folder.name)
        self.repo = top / "clone"
        self.repo.mkdir()
        tools = top / "tools"
        tools.mkdir()
        (top / "metadata.json").write_text(json.dumps(METADATA), encoding="utf-8")
        self.cargo = tools / "cargo"
        self.cargo.write_text(f"#!/bin/sh\ncat {top}/metadata.json\n", encoding="utf-8")
        self.cargo.chmod(0o755)
        self.environment = ENVIRONMENT | {"PATH": f"{tools}:{ENVIRONMENT['PATH']}"}
        self.git("init", "-q")
        self.commit("Start", "docs/VISION.md", "crates/omrif/src/plan.rs", "crates/dispatchrr-core/src/id.rs")

    def git(self, *arguments):
        names = ("-c", "user.name=t", "-c", "user.email=t@example.com")
        subprocess.run(["git", *names, *arguments], cwd=self.repo, env=self.environment, check=True)

    def commit(self, title, *files):
        for file in files:
            path = self.repo / file
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("a", encoding="utf-8") as opened:
                opened.write(f"{file}\n")

        self.git("add", "--all")
        self.git("commit", "-q", "--allow-empty", "-m", title)

    def run_git(self, *arguments):
        done = subprocess.run(
            ["git", *arguments], cwd=self.repo, env=self.environment, capture_output=True, encoding="utf-8", check=True
        )
        return done.stdout.strip()

    def run_script(self, *arguments):
        command = [sys.executable, SCRIPT, *arguments]
        return subprocess.run(
            command, cwd=self.repo, env=self.environment, capture_output=True, encoding="utf-8", check=False
        )

    def picked(self, *arguments):
        done = self.run_script(*arguments)
        self.assertEqual(done.returncode, 0, done.stderr)
        return answers(done.stdout)

    def test_a_change_to_documents_skips_every_check(self):
        self.commit("Edit", "docs/VISION.md", "README.md")
        self.assertEqual(self.picked("HEAD^"), set())

    def test_a_deleted_document_skips_every_check(self):
        self.git("rm", "-q", "docs/VISION.md")
        self.commit("Delete")
        self.assertEqual(self.picked("HEAD^"), set())

    def test_one_other_file_starts_its_checks(self):
        self.commit("Edit", "docs/VISION.md", ".vale.ini", "scripts/check-roadmap.py")
        self.assertEqual(self.picked("HEAD^"), {"tools-lint"})

    def test_two_slow_checks_of_code_wait_for_the_merge_queue(self):
        self.commit("Edit", "crates/dispatchrr-core/src/id.rs")
        waiting = {"container", "rust-version-not-too-high"}
        in_the_queue = self.picked("HEAD^")
        self.assertLessEqual(waiting, in_the_queue)
        self.assertEqual(self.picked("HEAD^", "--pull-request"), in_the_queue - waiting)

    def test_the_two_slow_checks_run_on_a_pull_request_that_edits_their_own_files(self):
        self.commit("Edit", "crates/omrif/src/plan.rs", "Dockerfile")
        self.assertIn("container", self.picked("HEAD^", "--pull-request"))
        self.commit("Edit", "crates/omrif/Cargo.toml")
        self.assertIn("rust-version-not-too-high", self.picked("HEAD^", "--pull-request"))

    def test_the_old_place_of_a_moved_file_counts(self):
        (self.repo / "docs/process").mkdir()
        self.git("mv", "crates/omrif/src/plan.rs", "docs/process/plan.md")
        self.commit("Move")
        self.assertEqual(self.picked("HEAD^"), CODE)

    def test_a_file_name_with_other_letters_counts(self):
        self.commit("Edit", "docs/process/gleisplan-für-später.md")
        self.assertEqual(self.picked("HEAD^"), set())

    def test_an_earlier_commit_of_the_change_counts(self):
        self.commit("Edit", "scripts/check-roadmap.py")
        self.commit("Edit", "docs/VISION.md")
        self.assertEqual(self.picked("HEAD~2"), {"tools-lint"})

    def test_changes_without_a_commit_count_only_if_the_caller_asks(self):
        self.commit("Edit", "docs/VISION.md")
        (self.repo / "Dockerfile").write_text("new\n", encoding="utf-8")
        (self.repo / "docs/VISION.md").write_text("edited\n", encoding="utf-8")
        self.assertEqual(self.picked("HEAD^"), set())
        self.assertEqual(self.picked("HEAD^", "--with-uncommitted"), {"container"})
        self.git("add", "Dockerfile")
        self.assertEqual(self.picked("HEAD^", "--with-uncommitted"), {"container"})
        self.git("rm", "-q", "crates/omrif/src/plan.rs")
        self.assertLessEqual(CODE, self.picked("HEAD^", "--with-uncommitted"))

    def test_every_check_runs_if_the_script_cannot_compare(self):
        self.commit("Edit", "docs/VISION.md")
        for base in ("", "missing", "HEAD"):
            with self.subTest(base=base):
                self.assertEqual(self.picked(base), EVERY_CHECK)

        self.assertEqual(self.picked(), EVERY_CHECK)

    def test_every_check_runs_if_the_change_undoes_an_earlier_one(self):
        self.commit("Edit the vision", "docs/VISION.md")
        self.git("revert", "--no-edit", "HEAD")
        self.assertEqual(self.picked("HEAD^", "--pull-request"), EVERY_CHECK)
        self.git("revert", "--no-edit", "HEAD")
        self.assertEqual(self.picked("HEAD^", "--pull-request"), EVERY_CHECK)
        self.commit('Back out "Edit the vision"', "docs/VISION.md")
        self.commit("Edit", "docs/VISION.md")
        self.assertEqual(self.picked("HEAD~2", "--pull-request"), EVERY_CHECK)

    def test_a_failed_cargo_starts_every_check_of_the_crates(self):
        self.commit("Edit", "crates/omrif/src/plan.rs")
        self.cargo.write_text("#!/bin/sh\necho 'no such crate' >&2\nexit 1\n", encoding="utf-8")
        done = self.run_script("HEAD^")
        self.assertEqual(answers(done.stdout), EVERY_CHECK)
        self.assertIn("no such crate", done.stderr)

    def test_the_script_says_why_it_cannot_read_the_answer_of_cargo(self):
        self.commit("Edit", "crates/omrif/src/plan.rs")
        self.cargo.write_text("#!/bin/sh\necho 'not JSON'\n", encoding="utf-8")
        done = self.run_script("HEAD^")
        self.assertEqual(answers(done.stdout), EVERY_CHECK)
        self.assertIn("Expecting value", done.stderr)

    def test_a_change_outside_the_crates_does_not_need_cargo(self):
        self.commit("Edit", "docs/VISION.md")
        self.cargo.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
        self.assertEqual(self.run_script("HEAD^").stderr, "")

    def test_the_script_names_a_file_for_each_check(self):
        self.commit("Edit", "Dockerfile")
        self.assertIn("container runs, because Dockerfile changed.", self.run_script("HEAD^").stderr)

    def test_the_script_says_whether_a_file_is_a_document(self):
        for file, status in (("docs/VISION.md", 0), ("docs/install.md", 1), ("scripts/check-roadmap.py", 1), ("", 1)):
            with self.subTest(file=file):
                self.assertEqual(self.run_script("--is-document", file).returncode, status)

    def script_tests(self, *arguments):
        """Returns the files that the script lists for pre-commit. If every test has to run, returns the reason."""
        done = self.run_script(*arguments[:1], "--files-for-script-tests", *arguments[1:])
        self.assertEqual(done.returncode, 0 if done.stdout else 1, done.stderr)
        return done.stdout.splitlines() or done.stderr

    def test_the_tests_of_our_scripts_get_every_changed_file(self):
        files = [
            ".ast-grep/rules/no-sleep.yml",
            "Cargo.lock",
            "LICENSE-MIT",
            "README.md",
            "agent-workflow/plugin/hooks/check.py",
            "crates/omrif/src/plan.rs",
            "docs/VISION.md",
            "docs/für später.md",
            "other-layouts/fetch.sh",
            "scripts/check-roadmap.py",
            "tools/screen-check/check.py",
        ]
        self.commit("Edit", *files)
        self.assertEqual(self.script_tests("HEAD^"), files)

    def test_some_files_start_every_test_of_our_scripts(self):
        for file in (
            ".pre-commit-config.yaml",
            ".github/workflows/ci.yml",
            ".github/pull_request_template.md",
            ".vale.ini",
            "docs/process/protected-files.txt",
            "docs/process/review.md",
            "scripts/pick-checks.py",
            "scripts/run-checks.sh",
            "tools/requirements-dev.txt",
            ".claude/settings.json",
            "a-new-file.toml",
        ):
            with self.subTest(file=file):
                self.commit("Edit", "scripts/check-roadmap.py", file)
                self.assertIn(f"because {file} changed", self.script_tests("HEAD^"))

    def test_a_repair_starts_only_the_tests_that_name_a_changed_file(self):
        files = [".github/workflows/ci.yml", "scripts/pick-checks.py", "scripts/run-checks.sh"]
        self.commit("Edit", *files)
        self.assertEqual(self.script_tests("HEAD^", "--repair"), files)

    def test_a_repair_of_a_workflow_does_not_start_the_rust_steps(self):
        for file, skipped in (
            (".github/workflows/ci.yml", "true"),
            ("scripts/check-opened-files.py", "true"),
            ("scripts/check-comment-density.py", "false"),
        ):
            with self.subTest(file=file):
                self.commit("Edit", file)
                self.assertIn(f"skip_rust_steps={skipped}\n", self.run_script("HEAD^", "--repair").stdout)
                self.assertIn("skip_rust_steps=false\n", self.run_script("HEAD^").stdout)

    def test_some_files_start_every_test_after_a_repair_too(self):
        for file in (
            ".pre-commit-config.yaml",
            ".github/pull_request_template.md",
            "docs/process/review.md",
            "tools/requirements-dev.txt",
        ):
            with self.subTest(file=file):
                self.commit("Edit", file)
                self.assertIn(f"because {file} changed", self.script_tests("HEAD^", "--repair"))

    def test_a_deleted_file_starts_every_test_of_our_scripts(self):
        self.git("rm", "-q", "crates/omrif/src/plan.rs")
        self.commit("Delete", "docs/VISION.md")
        self.assertIn("because crates/omrif/src/plan.rs was deleted", self.script_tests("HEAD^"))

    def test_every_test_of_our_scripts_runs_if_the_script_cannot_compare(self):
        self.commit("Edit", "docs/VISION.md")
        for base, reason in (
            ("", "no commit"),
            ("missing", "because of an error: git log"),
            ("HEAD", "no changed file"),
        ):
            with self.subTest(base=base):
                self.assertIn(reason, self.script_tests(base))

    def test_every_test_of_our_scripts_runs_if_the_change_undoes_an_earlier_one(self):
        self.commit('Back out "Edit the vision"', "docs/VISION.md")
        self.commit("Edit", "docs/VISION.md")
        self.assertIn("undoes an earlier one", self.script_tests("HEAD~2"))

    def test_two_trees_without_commits_can_be_compared(self):
        """scripts/run-checks.sh compares the staged files with the files of an earlier run."""
        old = self.run_git("write-tree")
        (self.repo / "docs/VISION.md").write_text("edited\n", encoding="utf-8")
        self.git("add", "--all")
        self.assertEqual(self.script_tests(old, self.run_git("write-tree")), ["docs/VISION.md"])

    def run_step(self, base):
        """Runs the step of ci.yml that starts the tests of our scripts. Returns the arguments that pre-commit gets."""
        stand_ins = {
            "python": f'#!/bin/sh\nexec "{sys.executable}" "$@"\n',
            "pre-commit": '#!/bin/sh\nprintf "%s\\n" "$@"\n',
        }
        for name, text in stand_ins.items():
            (self.cargo.parent / name).write_text(text, encoding="utf-8")
            (self.cargo.parent / name).chmod(0o755)

        settings = {"BASE": base, "RUNNER_TEMP": str(self.cargo.parent)}
        done = subprocess.run(
            ["bash", "-e", "-c", script_tests_step()["run"]],
            cwd=self.repo,
            env=self.environment | settings,
            capture_output=True,
            encoding="utf-8",
            check=True,
        )
        return done.stdout.splitlines()

    def test_github_gives_pre_commit_the_changed_files_or_starts_every_test(self):
        (self.repo / "scripts").mkdir()
        (self.repo / "scripts/pick-checks.py").write_bytes(SCRIPT.read_bytes())
        self.commit("Add the script")
        self.commit("Edit", "scripts/check-roadmap.py", "docs/two words.md")
        start = ["run", "program-tests"]
        changed = ["--show-diff-on-failure", "--files", "docs/two words.md", "scripts/check-roadmap.py"]
        everything = [*start, "--all-files", "--show-diff-on-failure"]
        self.assertEqual(self.run_step("HEAD^"), start + changed)
        self.assertEqual(self.run_step(""), everything)
        self.commit("Edit the settings", ".pre-commit-config.yaml")
        self.assertEqual(self.run_step("HEAD^"), everything)


# If a job's condition does not read the answer of pick-checks.py, the job runs after
# every change. The job `container` always runs, so each of its two slow steps reads
# the answer. The comment above that job in ci.yml gives the reason.
WORKFLOW = read_yaml((ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8"))
JOBS = WORKFLOW["jobs"]


def reads_answer(check, condition):
    return f"needs.pick-checks.outputs.skip_{check.replace('-', '_')} != 'true'" in str(condition)


def script_tests_step():
    [step] = [step for step in JOBS["check"]["steps"] if step.get("name") == "The tests of our scripts"]
    return step


def steps_of(check):
    """Returns the steps that ci.yml skips if the change cannot affect the check."""
    if check == "rust-steps":
        steps = JOBS["check"]["steps"] + JOBS["hygiene"]["steps"]
        return [step for step in steps if reads_answer(check, step.get("if"))]

    if check == "web-page-build":
        return JOBS[check]["steps"] + JOBS["web-page-browser"]["steps"]

    return JOBS[check]["steps"]


class Workflow(unittest.TestCase):
    def test_the_job_hands_on_every_answer(self):
        outputs = {f"skip_{check.replace('-', '_')}" for check in EVERY_CHECK}
        wanted = {name: f"${{{{ steps.pick.outputs.{name} }}}}" for name in outputs}
        self.assertEqual(JOBS["pick-checks"]["outputs"], wanted)

    def test_each_job_reads_its_own_answer(self):
        for check in EVERY_CHECK - {"rust-steps", "container"}:
            with self.subTest(check=check):
                self.assertEqual(JOBS[check]["needs"], "pick-checks")
                self.assertTrue(reads_answer(check, JOBS[check].get("if")))

        slow_steps = [step for step in JOBS["container"]["steps"] if "run" in step]
        self.assertEqual(len(slow_steps), 2)
        self.assertNotIn("if", JOBS["container"])
        for step in slow_steps:
            self.assertTrue(reads_answer("container", step.get("if")))

    def test_the_steps_that_read_no_rust_code_always_run(self):
        skipped = str(steps_of("rust-steps"))
        kept = str([step for job in ("check", "hygiene") for step in JOBS[job]["steps"] if "if" not in step])
        for command in ("pre-commit run --all-files", 'lychee" --offline'):
            self.assertIn(command, kept)

        for command in ("cargo clippy", "cargo nextest", "cargo hack", "cargo doc", "cargo-deny-action"):
            self.assertIn(command, skipped)
            self.assertNotIn(command, kept)

    def test_the_tests_of_our_scripts_run_in_a_step_of_their_own(self):
        """After a push to main, the step gets no commit to compare with, so every test runs.

        On a pull request and in the merge queue, the step needs a commit to compare
        with. Without one, every test would run there too.
        """
        steps = JOBS["check"]["steps"]
        [hooks] = [step for step in steps if step.get("name") == "Pre-commit hooks on every file"]
        self.assertEqual(hooks["env"], {"SKIP": "program-tests"})
        step = script_tests_step()
        self.assertEqual(step["if"], "${{ !cancelled() }}")
        base = "github.event_name == 'pull_request' && 'HEAD^' || github.event.merge_group.base_sha"
        self.assertEqual(step["env"], {"BASE": f"${{{{ {base} }}}}"})
        self.assertEqual(JOBS["pick-checks"]["steps"][1]["env"]["BASE"], step["env"]["BASE"])
        one_commit = "(github.event_name == 'push' || github.event_name == 'workflow_dispatch')"
        self.assertEqual(steps[0]["with"]["fetch-depth"], f"${{{{ {one_commit} && 1 || 0 }}}}")

    def test_the_notes_for_a_reviewer_run_on_every_pull_request(self):
        conditions = {step["run"].split()[1]: step.get("if") for step in JOBS["check"]["steps"] if "run" in step}
        for script in ("scripts/check-protected-files.sh", "scripts/changed-assertions.py"):
            with self.subTest(script=script):
                self.assertEqual(conditions[script], "github.event_name == 'pull_request'")

    def test_the_web_page_job_fails_unless_every_browser_passed_or_was_skipped(self):
        step = JOBS["web-page"]["steps"][0]
        self.assertEqual(step["env"]["SKIPPED"], "${{ needs.pick-checks.outputs.skip_web_page_build }}")
        cases = [("success", "false", 0), ("skipped", "true", 0), ("failure", "false", 1), ("skipped", "false", 1)]
        for result, skipped, status in [*cases, ("skipped", "", 1)]:
            with self.subTest(result=result, skipped=skipped):
                environment = ENVIRONMENT | {"RESULT": result, "SKIPPED": skipped}
                done = subprocess.run(["sh", "-c", step["run"]], env=environment, check=False)
                self.assertEqual(done.returncode, status)


class ChecksAtHome(unittest.TestCase):
    def test_github_also_skips_each_check_that_run_checks_can_skip(self):
        """scripts/run-checks.sh can skip the hook `tests` and the hooks with the alias `rust-steps`.

        If this test fails, the command of one of these hooks is missing from the steps
        that wait for `skip_rust_steps`. A mistake that the hook would find could then
        reach the main branch.
        """
        text = (ROOT / ".pre-commit-config.yaml").read_text(encoding="utf-8")
        hooks = [hook for hook in text.split("\n      - ") if re.search(r"(id: tests|alias: rust-steps)\n", hook)]
        entries = {}
        for hook in hooks:
            name = re.search(r"^ *id: (.+)$", hook, re.MULTILINE).group(1)
            entry = re.search(r"^ *entry: (.+)$", hook, re.MULTILINE).group(1)
            # In ci.yml, a setting such as RUSTFLAGS does the job of these two parts.
            entries[name] = entry.removeprefix("env RUSTDOCFLAGS=-Dwarnings ").removesuffix(" -- -D warnings")

        self.assertEqual(set(entries), {"clippy", "tests", "doctests", "web-build", "doc-build", "each-feature"})
        commands = [step["run"].strip() for step in steps_of("rust-steps") if "run" in step]
        for name, entry in entries.items():
            with self.subTest(hook=name):
                self.assertIn(entry, commands)

    def test_run_checks_finds_the_version_of_python_in_ci_yml(self):
        """If this test fails, scripts/run-checks.sh can no longer read the version in ci.yml.

        In that case, the checks run with your own Python (https://www.python.org/), even
        if GitHub uses another version.
        """
        script = (ROOT / "scripts/run-checks.sh").read_text(encoding="utf-8")
        command = re.search(r"version=\$\((sed .* \.github/workflows/ci\.yml)", script).group(1)
        done = subprocess.run(["sh", "-c", command], cwd=ROOT, capture_output=True, text=True, check=True)
        self.assertEqual(done.stdout.strip(), WORKFLOW["env"]["PYTHON_VERSION"])


def shell_test_command(folder):
    runner = "sh scripts/tests/run-shell-tests.sh"
    return runner if folder == "scripts/tests" else f"{runner} {folder}"


class ScriptTests(unittest.TestCase):
    """Checks the hooks that run the tests of our scripts on GitHub."""

    @classmethod
    def setUpClass(cls):
        settings = read_yaml((ROOT / ".pre-commit-config.yaml").read_text(encoding="utf-8"))
        cls.every_hook = [hook for group in settings["repos"] if group["repo"] == "local" for hook in group["hooks"]]
        cls.hooks = [hook for hook in cls.every_hook if hook.get("alias") == "program-tests" and "files" in hook]

    def started_by(self, file):
        return {hook["id"] for hook in self.hooks if re.search(hook["files"], file)}

    def test_a_change_to_one_script_starts_only_the_tests_that_name_it(self):
        """The hook `script-tests` runs every shell test outside scripts/tests/slow after a change to any script."""
        self.assertEqual(
            self.started_by("scripts/check-roadmap.py"), {"check-roadmap-tests", "script-tests", "update-roadmap-tests"}
        )
        for file in ("docs/VISION.md", "tools/screen-check/check.py", "LICENSE-MIT"):
            self.assertEqual(self.started_by(file), set())

    def test_a_change_to_a_test_starts_the_test(self):
        for hook in self.hooks:
            for file in re.findall(r"\S+/test\S*\.py", hook["entry"]):
                with self.subTest(file=file):
                    self.assertIn(hook["id"], self.started_by(file))

    def test_every_shell_test_has_a_hook_that_runs_its_folder(self):
        commands = [hook["entry"] for hook in self.hooks]
        for test in (ROOT / "scripts/tests").rglob("test-*.sh"):
            folder = test.parent.relative_to(ROOT).as_posix()
            with self.subTest(test=test.name):
                self.assertIn(shell_test_command(folder), commands)

    def test_a_change_to_a_file_that_the_slowest_test_reads_starts_it(self):
        """The test of run-checks.sh opens each file of this repository by a path that starts with `$root/`.

        The hook leaves out the settings of the hooks. A change to them starts every test.
        """
        test = "scripts/tests/slow/test-run-checks.sh"
        settings = ".pre-commit-config.yaml"
        files = set(re.findall(r"\$root/([\w./-]+)", (ROOT / test).read_text(encoding="utf-8")))
        self.assertLess({settings, "scripts/run-checks.sh"}, files)
        self.assertIn(settings, pick_checks.reason_for_every_script_test(settings, repair=True))
        for file in (files - {settings}) | {test, "scripts/tests/run-shell-tests.sh"}:
            with self.subTest(file=file):
                self.assertIn("run-checks-tests", self.started_by(file))

    def hooks_that_run(self, test):
        """Returns the hooks in `self.hooks` that run the test.

        If no command names the test or its folder, returns the hooks that a change to the
        test starts.
        """
        folder = str(PurePosixPath(test).parent)
        if folder.startswith("scripts/tests") and test.endswith(".sh"):
            return {hook["id"] for hook in self.hooks if hook["entry"] == shell_test_command(folder)}

        named = {hook["id"] for hook in self.every_hook if {test, folder} & set(hook["entry"].split())}
        return named & {hook["id"] for hook in self.hooks} if named else self.started_by(test)

    def opened_files(self):
        """Yields each test, the hooks that run the test, and a file that the test opens."""
        for test in tracked_files():
            if test.startswith("crates/") or not re.search(r"/tests/.*\.(py|sh)$", test):
                continue

            hooks = self.hooks_that_run(test)
            if hooks:
                yield from ((test, hooks, file) for file in files_read_by(test))

    def test_a_change_to_a_file_that_a_test_opens_starts_the_test(self):
        """GitHub skips a test if its hook does not name the changed file.

        After a repair, scripts/run-checks.sh skips some tests that GitHub runs.
        After a change to only documents, scripts/run-checks.sh skips all these tests. They
        still run if one of the documents is in `READ_BY_A_TEST`.
        """
        found = set()
        for test, hooks, file in self.opened_files():
            found.add(file)
            with self.subTest(test=test, file=file):
                if pick_checks.reason_for_every_script_test(file, repair=True) is None:
                    missing = hooks - self.started_by(file)
                    self.assertEqual(missing, set(), f"Add {file} to the `files` setting of these hooks.")

                if pick_checks.is_document(file):
                    message = f"Add {file} to READ_BY_A_TEST in scripts/compare-without-comments.py."
                    self.assertIn(file, compare_without_comments.READ_BY_A_TEST, message)

        # If the search for the files breaks, this test fails, because these files are
        # missing from the result.
        pages = {".github/pull_request_template.md", "agent-workflow/plugin/README.md", "docs/process/review.md"}
        self.assertLessEqual(pages | {".cargo/mutants.toml"}, found)


class FilesThatATestOpens(unittest.TestCase):
    """Tries the search for files on made-up tests. No test opens the page docs/not-opened.md."""

    def test_python(self):
        text = """
ROOT = Path(__file__).resolve().parents[2]
TOOL = Path(__file__).parent.parent
PAGES = ("docs/one.md", "docs/two.md")
made_up = Path(tempfile.mkdtemp())
text = [(ROOT / page).read_text() for page in PAGES]
(TOOL / "three" / "README.md").read_text()
(Path.cwd() / "four.md").read_text()
(made_up / "docs/not-opened.md").write_text("docs/not-opened.md")
"""
        expected = {"docs/one.md", "docs/two.md", "scripts/three/README.md", "four.md"}
        pages = {path for path in python_paths(text, ROOT / "scripts/tests/test.py") if path.suffix == ".md"}
        self.assertEqual(pages, {ROOT / page for page in expected})

    def test_python_that_lists_a_folder(self):
        text = '[page for page in (Path(__file__).parents[2] / "docs").glob("REQ*.md")]'
        self.assertIn(ROOT / "docs/REQUIREMENTS.md", python_paths(text, ROOT / "scripts/tests/test.py"))

    def test_shell(self):
        text = """
root=$(pwd)
top="$(cd "$(dirname "$0")/../.." && pwd)"
text=$(cat docs/one.md)
# "$root/docs/not-opened.md"
write() {
    echo a >>docs/not-opened.md
    git add docs/not-opened.md
}
echo "See docs/not-opened.md." >docs/not-opened.md
(cd "$made_up" && git add .)
grep -q a <docs/two.md
cd "$made_up" || exit 2
cp "$root/docs/three.md" docs/not-opened.md
cp "$rooted/docs/not-opened.md" .
cd "$root" || exit 2
grep -q a docs/four.md
script="$(pwd)/docs/five.md"
page=${root}/docs/six.md
vale --config="$top/docs/seven.md"
"""
        names = ("one", "two", "three", "four", "five", "six", "seven")
        pages = {path for path in shell_paths(text) if path.parent == ROOT / "docs"}
        self.assertEqual(pages, {ROOT / f"docs/{name}.md" for name in names})


class Runs(unittest.TestCase):
    """The run on main has to find a mistake that got through because a needed job was skipped."""

    def test_a_run_starts_after_every_push_to_main(self):
        self.assertEqual(WORKFLOW["on"]["push"], {"branches": ["main", "trial/**"]})

    def test_the_runs_on_main_take_turns(self):
        """If each merge canceled the run before it, the last known good commit would fall behind during a busy hour."""
        first_try = "github.event_name == 'push' && github.run_attempt == 1"
        own_group = f"(github.event_name == 'pull_request' || ({first_try})) && github.ref || github.run_id"
        self.assertEqual(
            WORKFLOW["concurrency"],
            {
                "group": f"${{{{ github.workflow }}}}-${{{{ {own_group} }}}}",
                "cancel-in-progress": "${{ github.event_name == 'pull_request' }}",
            },
        )

    def test_main_runs_every_job_of_the_merge_queue(self):
        """The run on main is allowed to leave out the job `advisories`.

        A new advisory can make that job fail although nobody changed our files.
        """
        self.assertEqual(set(jobs_after("push", JOBS)), set(jobs_after("merge_group", JOBS)) - {"advisories"})

    def test_the_nightly_run_has_the_jobs_that_can_fail_without_a_change_of_ours(self):
        nightly = {"advisories", "links", "mirror", "mutants", "new-random-input", "newest-jmri", "other-layouts"}
        nightly.add("random-failures")
        self.assertEqual(set(jobs_after("schedule", JOBS)), nightly | {"copied-text"})
        self.assertEqual(set(jobs_after("schedule", JOBS)) - set(jobs_after("push", JOBS)), nightly)


COMMENT_LINE = re.compile(r"^\s*(#|//[/!]*)(\s.*)?$", re.MULTILINE)
CHECKER = "tools/screen-check/"
# The job web-page-browser runs none of these files. It starts only check.py, which does
# not import rubric.py, measures.py, or railroad.py.
NOT_IN_THE_JOB = (
    "tests/",
    "grade.py",
    "try_jobs.py",
    "screencheck/rubric.py",
    "screencheck/measures.py",
    "screencheck/railroad.py",
)


def tracked_files():
    listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, env=ENVIRONMENT, capture_output=True, check=True)
    files = listed.stdout.decode().split("\0")[:-1]
    return [file for file in files if (ROOT / file).is_file()]


def text_of(file):
    """Returns the file without the lines that hold only a comment."""
    return COMMENT_LINE.sub("", (ROOT / file).read_text(encoding="utf-8", errors="replace"))


def names_in(text):
    """Returns each file name in the text.

    Because many folders have a README.md, the result gives each README.md with its
    folder.
    """
    found = set()
    for path in re.findall(r"[\w-][\w./-]*[\w-]", text):
        parts = path.split("/")
        found.add("/".join(parts[-2:]) if parts[-1] == "README.md" else parts[-1])

    return found


def used_files(text, files):
    """Returns the files that the text names, and the files that those files name."""
    left = {file: names_in(file) for file in files}
    used = []
    waiting = [text]
    while waiting:
        names = names_in(waiting.pop())
        for file in [file for file, name in left.items() if name <= names]:
            del left[file]
            used.append(file)
            waiting.append("" if file.endswith(".md") else text_of(file))

    return used


class ThisRepository(unittest.TestCase):
    """Compares the tables in scripts/pick-checks.py with the files that the jobs use.

    If one of these tests fails, it names a check and a file. Add the check to the row of
    the file in scripts/pick-checks.py.

    The tests look for the names of files in the jobs, in the crates, and in the scripts
    that the jobs run. They cannot find a job that reads a whole folder, or one that
    builds the name of a file from parts.
    """

    @classmethod
    def setUpClass(cls):
        cls.files = tracked_files()
        cls.crates = pick_checks.read_crates()

    def test_every_file_that_a_job_uses_starts_the_job(self):
        candidates = [file for file in self.files if file.startswith(("scripts/", "docs/", "tools/bench-limits/"))]
        crates = "\n".join(text_of(file) for file in self.files if re.match(r"crates/.*\.(rs|toml)$", file))
        checker = "\n".join(
            text_of(file)
            for file in self.files
            if file.startswith(CHECKER)
            and not file.endswith(".md")
            and not file.removeprefix(CHECKER).startswith(NOT_IN_THE_JOB)
        )
        found = set()
        for check in sorted(EVERY_CHECK):
            # check-opened-files.py and pick-checks.py name many files that they never open.
            # CASES has the two scripts, so this test can leave them out.
            text = str([step for step in steps_of(check) if "check-opened-files.py" not in step.get("run", "")])
            if check in pick_checks.RUST_BUILDS | {"speed"}:
                text += crates
            elif check == "web-page-build":
                text += checker
            elif check == "container":
                text += text_of("Dockerfile")

            for file in used_files(text, candidates):
                found.add((check, file))
                with self.subTest(check=check, file=file):
                    self.assertIn(check, pick_checks.checks_for(file, self.crates))

        # If the code that searches for file names breaks, this test fails, because
        # these files are missing from the result.
        self.assertLessEqual(
            {
                ("container", "docs/install.md"),
                ("container", "scripts/fetch-tool.sh"),
                ("oldest-rust", "scripts/download-mingw.sh"),
                ("speed", "tools/bench-limits/at_most.rs"),
                ("web-page-build", "docs/design/ux-foundation.md"),
            },
            found,
        )

    def test_the_speed_tests_run_after_a_change_to_a_crate_with_a_benchmark(self):
        benchmarks = [file for file in self.files if re.match(r"crates/[^/]+/benches/", file)]
        self.assertTrue(benchmarks)
        for file in benchmarks:
            with self.subTest(file=file):
                source = f"{file.partition('/benches/')[0]}/src/lib.rs"
                self.assertIn("speed", self.crates.checks_for(source))

    def test_every_markdown_file_has_a_place(self):
        """If a Markdown file is in no table, a change to it starts every check.

        If no check reads the file, put it in DOCUMENTS.
        """
        pages = [file for file in self.files if file.endswith(".md")]
        self.assertTrue(pages)
        lost = [page for page in pages if set(pick_checks.checks_for(page, self.crates)) == EVERY_CHECK]
        self.assertEqual(lost, [])

    def test_every_file_of_a_table_exists(self):
        patterns = [*pick_checks.DOCUMENTS, *(pattern for row, _ in pick_checks.READERS for pattern in row)]
        unused = [pattern for pattern in patterns if not any(pick_checks.fnmatchcase(f, pattern) for f in self.files)]
        self.assertEqual(unused, [])

    def test_the_program_uses_no_test_file_of_another_crate(self):
        """If only the tests of a crate change, GitHub does not build the web page or the container image.

        It also skips the speed tests.
        """
        shipped = [file for file in self.files if re.match(r"crates/[^/]+/(src|benches)/.*\.rs$", file)]
        self.assertTrue(shipped)
        for file in shipped:
            for path in re.findall(r'(?:path = |include\w*!\()"([^"]+)"', text_of(file).partition("#[cfg(test)]")[0]):
                used = os.path.relpath((ROOT / file).parent / path, ROOT)
                with self.subTest(file=file, used=used):
                    self.assertNotRegex(used, r"^crates/[^/]+/(tests|examples)/.*\.rs$")


if __name__ == "__main__":
    unittest.main()
