#!/usr/bin/env python3
"""Finds out which checks a change can affect.

    python3 scripts/pick-checks.py BASE
    python3 scripts/pick-checks.py BASE --pull-request
    python3 scripts/pick-checks.py BASE --with-uncommitted [--repair]
    python3 scripts/pick-checks.py BASE --files-for-script-tests [NEW] [--repair]
    python3 scripts/pick-checks.py --is-document FILE

BASE is the commit that the change starts from. To see the answer for your
branch, run this command:

    python3 scripts/pick-checks.py "$(git merge-base origin/main HEAD)"

The script prints a line such as `skip_speed=true` for each check. If the change can
affect the check, the line ends with `false`. The workflow .github/workflows/ci.yml
runs the script. GitHub (https://github.com/) skips a job only if the job's line ends
with `true`. The script also names one changed file for each check that has to run.

The tables `DOCUMENTS` and `READERS` say which checks read a file. For a file in crates/, the
script asks Cargo (https://doc.rust-lang.org/cargo/) which crates depend on the
changed crate. Every check has to run in these cases:

- A changed file is outside crates/ and in neither table.
- The script gets no commit, or git cannot compare that commit with HEAD.
- The change undoes an earlier one, so the title of its commit starts with `Revert "`
  or `Reapply "`, which git writes, or with `Back out "`, which a person can write. The
  check that found a mistake in the earlier change has to run on the new commit.

If Cargo fails, a change to a crate starts every check that reads crates.

With --pull-request, the script also skips two slow checks after a change to the code
of a crate. They are the build of the container image and the search for a
`rust-version` that is too high. They seldom fail, and the merge queue runs them.

With --with-uncommitted, the script also looks at your uncommitted changes and new
files. Run the script from the repository root. On your own computer,
scripts/run-checks.sh uses the option --with-uncommitted.

With --files-for-script-tests, the script answers another question: which tests of our
scripts can the change affect? Each of these tests has the alias `program-tests` in
.pre-commit-config.yaml, and its `files` setting names the files that it reads. The
script prints the changed files, one on each line, for the option `--files` of
pre-commit (https://pre-commit.com). pre-commit then runs the tests that read one of
the files. If every test has to run, the script prints no file. It gives the reason
and exits with status 1. The function `reason_for_every_script_test` decides whether a
changed file starts every test. On GitHub, the script compares BASE with HEAD.
scripts/run-checks.sh gives two hashes from `git write-tree` as BASE and NEW.

With --repair, if the change edits a workflow, scripts/run-checks.sh, or this script,
only the tests that name the changed file run. The steps that read Rust
(https://www.rust-lang.org/) code do not run after such a change, or after a change to
scripts/check-opened-files.py. scripts/run-checks.sh uses the option --repair after a
check failed on GitHub. GitHub still runs all these tests and steps after such a change.

To ask whether one file is a document, use --is-document. If the file is on the list
of documents below, the script exits with status 0. If not, the script exits with
status 1.

We use this script instead of paths-filter (https://github.com/dorny/paths-filter)
because our tests can run the script, and because paths-filter cannot find out which
crate uses which. The setting `paths-ignore` of GitHub would skip the whole workflow,
and GitHub would then wait forever for the required checks.

These tools also find the crates that a change affects:

- determinator (https://crates.io/crates/determinator)
- cargo-delta (https://crates.io/crates/cargo-delta)
- cargo-rail (https://crates.io/crates/cargo-rail)

With each one, we would still need the tables below, and GitHub would have to download
the tool before the other jobs can start. The last release of affected
(https://crates.io/crates/affected) is from 2024.
"""

import argparse
import json
import subprocess
import sys
from fnmatch import fnmatchcase
from pathlib import Path, PurePosixPath
from types import SimpleNamespace

# Most of these names are names of jobs in ci.yml. `rust-steps` stands for the steps
# of the jobs `check` and `hygiene` that read Rust (https://www.rust-lang.org/) code.
RUST_BUILDS = frozenset({"rust-steps", "oldest-rust", "rust-version-not-too-high", "windows", "coverage"})
PROGRAM = frozenset({"container", "web-page-build", "speed"})
WORKSPACE = RUST_BUILDS | PROGRAM | {"advisories"}
CHECKS = WORKSPACE | {"mutants-diff", "tools-lint", "workflows"}

# No check in the table below reads these files. The job `check` still looks at their
# wording and spelling, and the job `hygiene` checks their links. The settings file
# _typos.toml is on the list because only the spelling check reads it. A `*` also
# matches a slash, so `agent-workflow/*.md` includes agent-workflow/plugin/README.md.
#
# If you add a Markdown file, scripts/tests/test-pick-checks.py fails until the file
# is in `DOCUMENTS` or in `READERS`.
DOCUMENTS = (
    "docs/architecture/*.md",
    "docs/process/*.md",
    "docs/reference/*.md",
    "docs/requirements/*.md",
    "docs/REQUIREMENTS.md",
    "docs/ROADMAP.md",
    "docs/VISION.md",
    ".agents/agents/*.md",
    ".claude/agents/*.md",
    "agent-workflow/*.md",
    ".github/pull_request_template.md",
    "other-layouts/README.md",
    "tools/layout-roundtrip/README.md",
    "tools/screen-check/README.md",
    "_typos.toml",
)

# The first row that matches a file gives the checks that read the file. If a check
# starts to read another file, add the check to the row of that file. If the row of a
# script or a document leaves out a job that uses the file,
# scripts/tests/test-pick-checks.py usually fails.
READERS = (
    # A change to ci.yml can break any job.
    ((".github/workflows/ci.yml",), CHECKS),
    # These jobs run check-opened-files.py at their end, and it reads the tables on this page.
    (
        ("scripts/check-opened-files.py", "scripts/pick-checks.py"),
        CHECKS - {"advisories", "container", "mutants-diff", "rust-version-not-too-high", "windows"},
    ),
    ((".github/workflows/*",), {"workflows", "tools-lint"}),
    (("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"), WORKSPACE),
    (("clippy.toml", ".cargo/mutants.toml"), {"rust-steps"}),
    (("deny.toml",), {"rust-steps", "advisories"}),
    ((".cargo-crap.toml",), {"coverage"}),
    (("Dockerfile", ".dockerignore", "scripts/check-container.sh"), {"container"}),
    # A test of the server reads the settings examples in docs/install.md.
    # scripts/tests/test-pick-checks.py also expects "speed", because that job builds crates.
    (("docs/install.md",), RUST_BUILDS | {"container", "speed"}),
    (("scripts/install-dx.sh",), {"container", "web-page-build"}),
    (("scripts/fetch-tool.sh",), {"container", "web-page-build", "workflows", "rust-steps"}),
    (("scripts/download-mingw.sh",), {"oldest-rust", "rust-version-not-too-high"}),
    (
        ("scripts/check-rust-versions-needed.py", "scripts/tests/test-check-rust-versions-needed.py"),
        {"rust-version-not-too-high", "tools-lint"},
    ),
    (("scripts/run-speed-checks.py", "scripts/tests/test-run-speed-checks.py"), {"speed", "tools-lint"}),
    (("tools/bench-limits/*",), RUST_BUILDS | {"speed", "tools-lint"}),
    (
        (
            "scripts/check-comment-density.py",
            "scripts/comment-density/*",
            "scripts/tests/test-check-comment-density.py",
        ),
        {"rust-steps", "tools-lint"},
    ),
    (("docs/design/ux-foundation.md",), {"web-page-build"}),
    (("tools/screen-check/tests/*",), {"tools-lint"}),
    (("tools/screen-check/*",), {"web-page-build", "tools-lint"}),
    (("scripts/*", "tools/*", "agent-workflow/*", ".jscpd.json", ".editorconfig"), {"tools-lint"}),
    # Each of these files is read by no check, or only by checks that run after every
    # change or at night.
    (
        (
            ".vale.ini",
            ".vale/*",
            ".ast-grep/*",
            ".pre-commit-config.yaml",
            ".markdownlint-cli2.yaml",
            ".claude/settings.json",
            ".aislop/config.yml",
            ".gitignore",
            ".gitmodules",
            "other-layouts/*",
            ".github/dependabot.yml",
            ".vscode/*",
            "docs/process/protected-files.txt",
            "l10n.toml",
            "LICENSE-*",
            "lychee.toml",
            "ruff.toml",
            "rustfmt.toml",
        ),
        set(),
    ),
)

# Tests of several scripts read the first two files, so a change to one of these files
# starts every test on GitHub. The `files` settings do not name the two files. If they
# did, a person would have to wait for slow tests before a commit. The last file has the
# versions of the tools that the tests use.
STARTS_EVERY_SCRIPT_TEST = {
    "docs/process/protected-files.txt",
    "docs/process/review.md",
    "tools/requirements-dev.txt",
}
# These files decide which tests run, so a change to one of them also starts every test.
# After a repair, only the tests that name the changed file run.
DECIDES_WHICH_TESTS_RUN = (
    ".github/workflows/*",
    "scripts/pick-checks.py",
    "scripts/run-checks.sh",
)
# If a test of our scripts reads a file in one of these places, the test's `files`
# setting names the file.
NAMED_BY_THE_TESTS = (
    ".ast-grep/*",
    "agent-workflow/*",
    "crates/*",
    "docs/*",
    "scripts/*",
    "tools/*",
    "other-layouts/*",
    "Cargo.lock",
    "Cargo.toml",
    "Dockerfile",
    "LICENSE-*",
    "l10n.toml",
)


# GitHub runs the steps that read Rust code after a change to one of these files. On your
# computer, those steps use none of the files, so a repair does not need the steps.
USED_BY_RUST_STEPS_ONLY_ON_GITHUB = {
    ".github/workflows/ci.yml",
    "scripts/check-opened-files.py",
    "scripts/pick-checks.py",
}


def git(*arguments):
    done = subprocess.run(["git", *arguments], capture_output=True, encoding="utf-8", check=False)
    if done.returncode != 0:
        raise OSError(f"git {arguments[0]}: {done.stderr.strip()}")

    return done.stdout


def is_document(file):
    in_main_folder = "/" not in file and file.endswith(".md")
    return in_main_folder or any(fnmatchcase(file, pattern) for pattern in DOCUMENTS)


class Crates:
    """Holds the crates of the workspace and finds the checks that build each one."""

    def __init__(self, metadata):
        """Reads the objects that `read_json` made from the output of `cargo metadata`."""
        self.uses = {package.name: package.dependencies for package in metadata.packages}
        top = Path(metadata.workspace_root)
        self.folders = {
            Path(package.manifest_path).parent.relative_to(top).as_posix(): package.name
            for package in metadata.packages
        }
        page = self.built_for("dispatchrr-web")
        with_benchmark = [
            package.name for package in metadata.packages if any("bench" in target.kind for target in package.targets)
        ]
        self.built_by = {
            "web-page-build": page,
            "container": page | self.built_for("dispatchrr-server"),
            "speed": frozenset().union(*(self.built_for(name, with_tests=True) for name in with_benchmark)),
        }

    def built_for(self, crate, *, with_tests=False):
        """Returns the crate and every crate of ours that Cargo builds for it.

        If `with_tests` is true, the result also has the crates that only the tests
        and benchmarks of `crate` use.
        """
        found = {crate}
        waiting = [(crate, with_tests)]
        while waiting:
            name, also_tests = waiting.pop()
            for used in self.uses[name]:
                if used.name in self.uses and used.name not in found and (also_tests or used.kind != "dev"):
                    found.add(used.name)
                    waiting.append((used.name, False))

        return frozenset(found)

    def checks_for(self, file):
        folder = "/".join(PurePosixPath(file).parts[:2])
        crate = self.folders.get(folder)
        if crate is None:
            return CHECKS

        # Cargo runs the examples in the READMEs of some crates as tests.
        if file.endswith(".md"):
            return {"rust-steps", "oldest-rust"}

        builds = {check for check, crates in self.built_by.items() if crate in crates}
        checks = RUST_BUILDS | {"tools-lint"}
        if file.endswith("/Cargo.toml"):
            return checks | builds | {"advisories"}

        if not file.endswith(".rs"):
            return checks | builds

        # Cargo compiles these files only for a test, an example, or a benchmark.
        extra = PurePosixPath(file).parts[2]
        if extra in {"tests", "examples"}:
            return checks

        if extra == "benches":
            return checks | (builds & {"speed"})

        return checks | builds | {"mutants-diff"}


def read_json(text):
    """Reads JSON so that the code can write `package.name` to get the field `name` of an object `package`."""
    return json.loads(text, object_hook=lambda fields: SimpleNamespace(**fields))


def read_crates():
    """Asks Cargo for the crates of the workspace. If Cargo fails, returns `None`."""
    command = ["cargo", "metadata", "--format-version=1", "--no-deps"]
    try:
        done = subprocess.run(command, capture_output=True, encoding="utf-8", check=True)
        return Crates(read_json(done.stdout))
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, AttributeError) as error:
        reason = getattr(error, "stderr", None) or error
        print(f"::warning::Every check of the crates runs, because Cargo did not list them: {reason}", file=sys.stderr)
        return None


def checks_for(file, crates):
    """Returns the checks that a change to the file can affect."""
    if is_document(file):
        return frozenset()

    if file.startswith("crates/"):
        return CHECKS if crates is None else crates.checks_for(file)

    for patterns, checks in READERS:
        if any(fnmatchcase(file, pattern) for pattern in patterns):
            return checks

    return CHECKS


def left_for_the_queue(file):
    """Returns the slow checks that a pull request leaves to the merge queue if this file changes."""
    if not file.startswith("crates/"):
        return set()

    if file.endswith("/Cargo.toml"):
        return {"container"}

    return {"container", "rust-version-not-too-high"}


def changed_files(base, *, with_uncommitted):
    # With --no-renames, git lists the old name and the new name of a moved file.
    compare = ("diff", "--no-renames", "--name-only", "-z", base)
    if not with_uncommitted:
        return git(*compare, "HEAD").split("\0")[:-1]

    # `git diff` lists a new file only after someone stages the file.
    new_files = git("ls-files", "--others", "--exclude-standard", "-z")
    return (git(*compare) + new_files).split("\0")[:-1]


def undoes_a_change(base):
    titles = git("log", "--format=%s", f"{base}..HEAD").splitlines()
    return any(title.startswith(('Revert "', 'Reapply "', 'Back out "')) for title in titles)


class EveryTestRuns(Exception):
    """Raised if every test of our scripts has to run. The message of the exception gives the reason."""


def reason_for_every_script_test(file, *, repair):
    """If a change to the file has to start every test of our scripts, returns the reason.

    `repair` is true if the change repairs a failure on GitHub.
    """
    if file in STARTS_EVERY_SCRIPT_TEST:
        return f"{file} changed"

    # pre-commit ignores the name of a deleted file, so it would not run the tests
    # that read the file.
    if not Path(file).exists():
        return f"{file} was deleted"

    if any(fnmatchcase(file, pattern) for pattern in DECIDES_WHICH_TESTS_RUN):
        return None if repair else f"{file} changed"

    if any(fnmatchcase(file, pattern) for pattern in NAMED_BY_THE_TESTS):
        return None

    # A test reads .github/pull_request_template.md, so a Markdown file in a hidden
    # folder starts every test. No test reads a Markdown file in the main folder of
    # the repository.
    if file.endswith(".md") and not file.startswith("."):
        return None

    return f"{file} changed, and the `files` setting of a test that reads the file may not name it"


def files_for_script_tests(base, new, *, repair):
    """Returns the changed files. If every test of our scripts has to run, raises `EveryTestRuns` with the reason."""
    if not base:
        raise EveryTestRuns("there is no commit to compare with")

    try:
        # `git write-tree` prints the hash of a set of files, so there is no commit title
        # to read for such a hash.
        if new == "HEAD" and undoes_a_change(base):
            raise EveryTestRuns("the change undoes an earlier one")

        files = git("diff", "--no-renames", "--name-only", "-z", base, new).split("\0")[:-1]
    except OSError as error:
        raise EveryTestRuns(f"of an error: {error}") from None

    if not files:
        raise EveryTestRuns("git lists no changed file")

    for file in files:
        reason = reason_for_every_script_test(file, repair=repair)
        if reason:
            raise EveryTestRuns(reason)

    return files


def pick(base, *, pull_request, with_uncommitted, repair):
    """Returns the checks that have to run, each with the reason."""
    if not base:
        return dict.fromkeys(CHECKS, "there is no commit to compare with")

    try:
        undoes = undoes_a_change(base)
        files = changed_files(base, with_uncommitted=with_uncommitted)
    except OSError as error:
        return dict.fromkeys(CHECKS, f"of an error: {error}")

    if undoes:
        return dict.fromkeys(CHECKS, "the change undoes an earlier one")

    if not files:
        return dict.fromkeys(CHECKS, "git lists no changed file")

    crates = None  # nomut - checks_for uses this value only for a file in a crate
    if any(file.startswith("crates/") for file in files):
        crates = read_crates()

    picked = {}
    for file in files:
        checks = set(checks_for(file, crates))
        if pull_request:
            checks -= left_for_the_queue(file)

        if repair and file in USED_BY_RUST_STEPS_ONLY_ON_GITHUB:
            checks.discard("rust-steps")

        for check in checks:
            picked.setdefault(check, f"{file} changed")

    return picked


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base", nargs="?", default="", help="the commit that the change starts from")
    parser.add_argument("--pull-request", action="store_true", help="skip what the merge queue runs later")
    parser.add_argument("--with-uncommitted", action="store_true", help="also look at uncommitted changes")
    parser.add_argument(
        "--files-for-script-tests",
        nargs="?",
        const="HEAD",
        metavar="NEW",
        help="list the changed files for the tests of our scripts",
    )
    parser.add_argument(
        "--repair", action="store_true", help="the change repairs a failure on GitHub, so fewer checks have to run"
    )
    parser.add_argument("--is-document", metavar="FILE", help="ask whether FILE is a document that no job needs")
    args = parser.parse_args()
    if args.is_document is not None:
        return 0 if is_document(args.is_document) else 1

    if args.files_for_script_tests is not None:
        try:
            files = files_for_script_tests(args.base, args.files_for_script_tests, repair=args.repair)
            print("\n".join(files))
        except EveryTestRuns as reason:
            print(f"Every test of our scripts runs, because {reason}.", file=sys.stderr)
            return 1

        return 0

    picked = pick(args.base, pull_request=args.pull_request, with_uncommitted=args.with_uncommitted, repair=args.repair)
    for check in sorted(CHECKS):
        print(f"skip_{check.replace('-', '_')}={'false' if check in picked else 'true'}")
        if check in picked:
            print(f"{check} runs, because {picked[check]}.", file=sys.stderr)

    return 0


if __name__ == "__main__":
    sys.exit(main())
