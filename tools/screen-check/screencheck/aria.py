"""[aria-snapshot]: saves the accessibility tree of each view with --baseline and matches it with --compare.

Playwright (https://playwright.dev/) saves the tree as an ARIA snapshot. The tree has the roles, names, states,
and link targets that a screen reader gets. With --compare, `to_match_aria_snapshot` compares the page with the
saved file. Each baseline file starts with `/children: deep-equal`. That line makes the check fail if the page
gains or loses an element. The file is plain YAML and may be edited by hand. Some names keep changing, such as
the time on a clock. Write those as a /regex/.
"""

import difflib
from pathlib import Path

from playwright.sync_api import expect

from .visual import shot_name

STRICT = "- /children: deep-equal\n"
MATCH_TIMEOUT_MS = 1000  # the page has settled already; a longer wait would only slow down a mismatch
LINES_SHOWN = 4


def snapshot(page):
    """The accessibility tree of the whole page, as Playwright writes it."""
    return page.locator("body").aria_snapshot()


def changed_lines(old, new):
    """The first lines that differ between two snapshots, marked - (gone) and + (new), on one line."""
    lines = difflib.unified_diff(old.splitlines(), new.splitlines(), lineterm="", n=0)
    changed = [f"{line[0]} {line[1:].strip()}" for line in lines if line[:1] in "-+" and line[:3] not in ("---", "+++")]
    more = f" and {len(changed) - LINES_SHOWN} more" if len(changed) > LINES_SHOWN else ""
    return " | ".join(changed[:LINES_SHOWN]) + more


def compare_snapshot(run, page, place, saved):
    """[aria-snapshot]: the page's tree must match the saved one."""
    template = saved.read_text(encoding="utf-8")
    try:
        expect(page.locator("body")).to_match_aria_snapshot(template, timeout=MATCH_TIMEOUT_MS)
    except AssertionError:
        old = template.removeprefix(STRICT)
        run.report.add(place, "aria-snapshot", "accessibility tree differs: " + changed_lines(old, snapshot(page)))


def baseline_or_compare_aria(run, page, place):
    """Saves the view's accessibility tree as a baseline, matches it against the saved one, or does both."""
    if not run.report.wants("aria-snapshot"):
        return
    name = shot_name(place, "aria.yml")
    if run.args.baseline:
        file = Path(run.args.baseline) / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(STRICT + snapshot(page) + "\n", encoding="utf-8")
    if not run.args.compare:
        return
    saved = Path(run.args.compare) / name
    if not saved.exists():
        run.report.add(place, "aria-snapshot", "no baseline accessibility tree for this view")
        return
    compare_snapshot(run, page, place, saved)
