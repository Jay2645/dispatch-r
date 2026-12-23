"""[equal-access]: IBM Equal Access's accessibility rules (ace.js), run in the page like axe.

It reads the page differently from axe and finds some things axe misses (and the other way round). Only
definite failures are reported (not "needs review"); each prints as `equal-access:<rule-id>`.
"""

import json

from .output import complain
from .session import painted_background
from .sourcelint import LINT

ACE_SCRIPT = LINT / "node_modules" / "accessibility-checker-engine" / "ace.js"  # pinned in lint/package.json
POLICY = "IBM_Accessibility"
RUN_SIZES = {"412", "1280"}  # it is slow, so only a phone and a desktop size
_RUN = """() => new ace.Checker().check(document, [%s]).then(report => report.results
    .filter(r => r.value[0] === 'VIOLATION' && r.value[1] === 'FAIL')
    .map(r => [r.ruleId, r.path.dom || '', r.message]))"""


def ace_installed():
    """Checks that the engine script is installed, and prints how to install it if it is missing."""
    if ACE_SCRIPT.exists():
        return True
    complain("IBM Equal Access is not installed: run `npm ci --prefix tools/screen-check/lint`")
    return False


def ace_source(run):
    """The engine script, read once."""
    if run.ace_source is None:
        run.ace_source = ACE_SCRIPT.read_text(encoding="utf-8")
    return run.ace_source


def check_equal_access(run, page, place):
    """Runs the engine on the page as it is now, and reports its definite failures."""
    if place.size not in RUN_SIZES or not run.report.wants("equal-access"):
        return
    page.evaluate(ace_source(run))
    with painted_background(page):
        found = page.evaluate(_RUN % json.dumps(POLICY))
    for rule, path, message in found:
        run.report.add(place, f"equal-access:{rule}", f"{path} {message}")
