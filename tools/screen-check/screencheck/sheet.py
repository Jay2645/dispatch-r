"""The contact sheet (--sheet): reg-cli's HTML report of every view's screenshot at four sizes.

The sweep saves the screenshots in <sheet>/actual (visual.save_for_sheet). reg-cli (pinned in
lint/package.json) lays them out in <sheet>/index.html; with --compare it sets each beside its baseline,
with a difference picture, a slider, and a blink view, and lists changed views first. The problems
themselves are in the tool's output and --summary, not on the sheet.
"""

import subprocess
from pathlib import Path

from .report import Place
from .sourcelint import BIN

TIMEOUT_SECONDS = 600


def reg_cli_command(folder, expected):
    """The reg-cli command that compares <folder>/actual with `expected` and writes the report."""
    return [
        str(BIN / "reg-cli"),
        str(folder / "actual"),
        str(expected),
        str(folder / "diff"),
        "--report",
        str(folder / "index.html"),
        "--json",
        str(folder / "reg.json"),
        "--ignoreChange",  # changes are reported by [visual-diff]; the sheet only shows them
        "--enableAntialias",
        "--thresholdRate",
        "0",  # any changed pixel, as [visual-diff] judges
    ]


def write_sheet(run):
    """Writes <sheet>/index.html from the screenshots the sweep saved."""
    folder = Path(run.args.sheet).resolve()
    expected = Path(run.args.compare).resolve() if run.args.compare else folder / "expected"
    expected.mkdir(parents=True, exist_ok=True)
    (folder / "actual").mkdir(parents=True, exist_ok=True)
    place = Place("all", "all", "any", "any", "#sheet")
    try:
        result = subprocess.run(  # noqa: S603 - the pinned reg-cli
            reg_cli_command(folder, expected), capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS
        )
    except (OSError, subprocess.TimeoutExpired) as error:  # the sweep's findings must still be printed
        run.report.add(place, "tool-error", f"reg-cli could not run: {str(error)[:200]}")
        return
    if result.returncode:
        message = (result.stderr or result.stdout).strip()[:200]
        run.report.add(place, "tool-error", f"reg-cli exited {result.returncode}: {message}")
