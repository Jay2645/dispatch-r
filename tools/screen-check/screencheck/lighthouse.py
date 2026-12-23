"""[lighthouse]: runs mobile audits on each page.

Each page is loaded once, on an emulated phone, and only the audits in AUDITS run. Lighthouse
(https://github.com/GoogleChrome/lighthouse) uses the Chromium (https://www.chromium.org/) that comes with
Playwright (https://playwright.dev/). The version of Lighthouse is set in lint/package.json. A page can hold
several views, and Lighthouse tests the one that shows when the page opens. Lighthouse 13 has no `font-size` or
`tap-targets` audit, so the screen check measures text and touch targets itself, in `min-text` and
`touch-target`. AUDITS leaves out the accessibility audits in Lighthouse, because they come from axe, which the
screen check runs directly.
"""

import json
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

from .output import complain
from .report import Place
from .sourcelint import BIN

# The audits that judge how the page holds up on a phone, by their IDs in Lighthouse.
AUDITS = (
    "viewport-insight",  # a viewport meta that makes the page fit a phone, with no tap delay
    "forced-reflow-insight",  # script that reads layout right after changing it
    "non-composited-animations",  # animations the phone must repaint on every frame
    "dom-size-insight",  # a document so large that every layout is slow
    "image-size-responsive",  # pictures too small for a phone's pixel density
    "image-aspect-ratio",  # pictures drawn squashed or stretched
    "unsized-images",  # pictures with no size, which shift the layout when they arrive
    "paste-preventing-inputs",  # fields that refuse pasted text
    "deprecations",  # browser features that are going away
)
SIZE = "412"  # Lighthouse's emulated phone is 412 pixels wide
FINE_SCORE = 1
ITEMS_SHOWN = 3
TIMEOUT_SECONDS = 300


def lighthouse_installed():
    """Checks that the pinned Lighthouse is installed, and prints how to install it if it is missing."""
    if (BIN / "lighthouse").exists():
        return True
    complain("lighthouse is not installed: run `npm ci --prefix tools/screen-check/lint`")
    return False


def chromium_path():
    """Finds the Chromium that Playwright installed. Every other check uses it too."""
    with sync_playwright() as playwright:
        return playwright.chromium.executable_path


def run_lighthouse(url, chromium):
    """Lighthouse's JSON report for one page."""
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder) / "report.json"
        command = [
            str(BIN / "lighthouse"),
            url,
            "--form-factor=mobile",
            "--only-audits=" + ",".join(AUDITS),
            "--output=json",
            f"--output-path={out}",
            # Without the sandbox, as Playwright starts this same browser for every other check: Ubuntu 24.04,
            # which CI runs on, does not let an unprivileged browser make its own sandbox.
            "--chrome-flags=--headless=new --no-sandbox",
            "--quiet",
        ]
        env = {**os.environ, "CHROME_PATH": chromium}
        run = subprocess.run(  # noqa: S603 - the pinned Lighthouse
            command, capture_output=True, text=True, check=False, timeout=TIMEOUT_SECONDS, env=env
        )
        if run.returncode:
            raise RuntimeError(f"lighthouse exited {run.returncode}: {run.stderr.strip()[-300:]}")
        return json.loads(out.read_text(encoding="utf-8"))


def item_label(item):
    """The element, script, or picture that one item of an audit's details is about."""
    node = item.get("node") or {}
    return node.get("selector") or node.get("snippet") or item.get("url") or item.get("source", {}).get("url", "")


# Score modes of an audit that has nothing to judge on this page, so it has no score.
UNSCORED = {"notApplicable", "informative", "manual"}


def failed(audit, items):
    """True for an audit that scored below full marks, or an informative one (non-composited-animations is
    one) that found something on the page."""
    mode, score = audit.get("scoreDisplayMode"), audit.get("score")
    if mode == "informative":
        return bool(items)
    if mode in UNSCORED or score is None:
        return False
    return score < FINE_SCORE


def failures(report):
    """Lists a `(check, text)` pair for each audit that scored below full marks. The check is named
    `lighthouse:<audit>`. If Lighthouse could not run an audit, the check is named `tool-error`."""
    out = []
    for audit_id in AUDITS:
        audit = report["audits"].get(audit_id)
        if not audit or audit.get("scoreDisplayMode") == "error":
            reason = (audit or {}).get("errorMessage", "missing from the report")
            out.append(("tool-error", f"lighthouse could not run the {audit_id} audit: {reason}"))
            continue
        items = [item_label(i) for i in (audit.get("details") or {}).get("items", [])]
        if not failed(audit, items):
            continue
        shown = ", ".join(label for label in items[:ITEMS_SHOWN] if label)
        value = audit.get("displayValue", "")
        out.append((f"lighthouse:{audit_id}", " ".join(part for part in (audit["title"], value, shown) if part)))
    return out


def check_lighthouse(report, targets):
    """Runs Lighthouse on each page and adds what it finds as `lighthouse:<audit>`."""
    if not report.wants("lighthouse"):
        return
    chromium = chromium_path()
    for target in targets:
        place = Place(target.name, SIZE, "light", "any")  # the page as it loads, before any look is chosen
        try:
            found = failures(run_lighthouse(target.url, chromium))
        except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as error:
            report.add(place, "tool-error", f"lighthouse could not run: {str(error)[:200]}")
            continue
        for check, text in found:
            report.add(place, check, text)
