"""Checks the source of the page before any browser starts.

The check runs html-validate (https://html-validate.org/) and stylelint (https://stylelint.io/). Both run from
the packages pinned in lint/package.json (`npm ci --prefix tools/screen-check/lint`). The check skips pages that
are given as a web address. If the packages are missing, the run stops and prints how to install them.
"""

import json
import shutil
import subprocess
import tempfile
from pathlib import Path

from .output import complain
from .report import Place

SOURCE_CHECKS = {"html-validate", "stylelint"}  # found in the source, with no browser
LINT = Path(__file__).resolve().parent.parent / "lint"
BIN = LINT / "node_modules" / ".bin"  # the command-line tools pinned in lint/package.json
TIMEOUT_SECONDS = 120
HTML_VALIDATE_EXIT = (0, 1)  # 1: problems found
STYLELINT_EXIT = (0, 2)  # 2: problems found


def sourcelint_installed():
    """Checks that node and both pinned linters are installed, and prints the install command if anything is missing."""
    if shutil.which("node") and (BIN / "stylelint").exists() and (BIN / "html-validate").exists():
        return True
    complain("html-validate and stylelint are not installed: needs node and `npm ci --prefix tools/screen-check/lint`")
    return False


def run_linter(name, arguments, ok_exit_codes, cwd=LINT):
    """Runs one linter from the pinned packages and returns its JSON report, or raises with its error message.

    The report goes through a file because html-validate cuts a long report short in a pipe.
    """
    with tempfile.TemporaryDirectory() as folder:
        report = Path(folder) / "report.json"
        command = [str(BIN / name), *arguments(report)]
        run = subprocess.run(  # noqa: S603 - the linters pinned in lint/package.json
            command, capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS, cwd=cwd
        )
        if run.returncode not in ok_exit_codes:
            raise RuntimeError(f"{name} exited {run.returncode}: {run.stderr.strip()[:300]}")
        return json.loads(report.read_text(encoding="utf-8"))


def html_problems(path):
    """(rule, line, message) for each html-validate finding in the file."""
    found = run_linter(
        "html-validate", lambda out: ["-f", f"json={out}", "-c", ".htmlvalidate.json", str(path)], HTML_VALIDATE_EXIT
    )
    return [(m["ruleId"], m.get("line", 0), m["message"]) for f in found for m in f["messages"]]


def css_problems(path):
    """(rule, line, message) for each stylelint finding in the file (a CSS syntax error is one too)."""
    found = run_linter(
        "stylelint",
        lambda out: ["-f", "json", "--output-file", str(out), "--config", "stylelint.config.mjs", str(path)],
        STYLELINT_EXIT,
    )
    return [(w["rule"], w["line"], w["text"]) for f in found for w in f["warnings"]]


def check_source(report, files):
    """Adds the source findings for each page file (name -> path) to the report."""
    if not report.wants("html-validate", "stylelint") or not files:
        return
    for name, path in sorted(files.items()):
        place = Place(name, "all", "any", "any", "#source")
        for check, finder in (("html-validate", html_problems), ("stylelint", css_problems)):
            if not report.wants(check):
                continue
            try:
                found = finder(path)
            except (RuntimeError, OSError, subprocess.TimeoutExpired, ValueError) as error:
                report.add(place, "tool-error", f"{check} could not run: {str(error)[:150]}")
                continue
            for rule, line, message in found:
                report.add(place, f"{check}:{rule}", f"line {line}: {message}")
