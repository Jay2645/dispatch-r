"""Screenshots: saved as a baseline, or compared with one (--baseline, --compare).

odiff (https://github.com/dmtrKovalenko/odiff) compares each screenshot with its baseline, pixel by pixel. The
version of odiff is set in lint/package.json. A font can look slightly different from one run to the next, and
odiff ignores that by skipping the smoothed edges of letters.
"""

import re
import subprocess
import tempfile
from pathlib import Path

from .sourcelint import BIN

ODIFF_SAME, ODIFF_SIZE, ODIFF_PIXELS = 0, 21, 22  # odiff's exit codes
TIMEOUT_SECONDS = 60


def shot_name(place, extension):
    """Builds the file name for one view's picture or accessibility tree.

    The name looks like "<page>/<look>-<theme>-<size>-<view>.<ext>". Every run uses the
    same names, so the files from two runs can be compared.
    """
    page = re.sub(r"[^A-Za-z0-9._-]+", "_", Path(place.page).stem)
    view = re.sub(r"[^A-Za-z0-9._-]+", "_", place.view.lstrip("#")) or "start"
    return f"{page}/{place.look}-{place.theme}-{place.size}-{view}.{extension}"


def save_shot(folder, place, png):
    """Writes a screenshot under `folder` by its place; returns the file."""
    file = Path(folder) / shot_name(place, "png")
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_bytes(png)
    return file


def whole_view(page):
    """A picture of the whole view, below the fold too, with animations stopped."""
    return page.screenshot(full_page=True, animations="disabled")


def save_for_sheet(run, page, place):
    """Saves the screenshot the contact sheet shows (sheet.py)."""
    save_shot(Path(run.args.sheet) / "actual", place, whole_view(page))


def odiff(old, new):
    """odiff's verdict on two PNG files: None if they match, else what differs, in words."""
    command = [
        str(BIN / "odiff"),
        str(old),
        str(new),
        "--parsable-stdout",
        "--antialiasing",
        "--fail-on-layout",
        "--threshold",
        "0",
    ]
    run = subprocess.run(command, capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS)  # noqa: S603 - the pinned odiff
    if run.returncode == ODIFF_SAME:
        return None
    if run.returncode == ODIFF_SIZE:
        return "page size changed"
    if run.returncode != ODIFF_PIXELS:
        raise RuntimeError(f"odiff exited {run.returncode}: {(run.stderr or run.stdout).strip()[:200]}")
    # Any pixel odiff counts is a change: it already leaves anti-aliased edges out.
    try:
        count = int(run.stdout.strip().split(";")[0])
    except ValueError as error:
        raise RuntimeError(f"odiff gave output that could not be read: {run.stdout.strip()[:100]}") from error
    return f"{count} pixels differ from the baseline"


def compare_shot(run, place, png):
    """[visual-diff]: the screenshot against the saved one."""
    old = Path(run.args.compare) / shot_name(place, "png")
    if not old.exists():
        run.report.add(place, "visual-diff", "no baseline image for this view")
        return
    try:
        with tempfile.TemporaryDirectory() as folder:
            what = odiff(old, save_shot(folder, place, png))
    except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as error:
        run.report.add(place, "tool-error", f"odiff could not run: {str(error)[:150]}")
        return
    if what:
        run.report.add(place, "visual-diff", what)


def baseline_or_compare(run, page, place):
    """Saves the screenshot as a baseline, compares it with the saved one, or does both."""
    png = whole_view(page)
    if run.args.baseline:
        save_shot(run.args.baseline, place, png)
    if run.args.compare and run.report.wants("visual-diff"):
        compare_shot(run, place, png)
