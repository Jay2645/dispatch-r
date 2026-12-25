"""Uses axe-core (https://github.com/dequelabs/axe-core) to check the page against levels A and AA of WCAG 2.2."""

import json
from typing import NamedTuple

from .checklist import AXE_TAGS
from .output import complain
from .session import js, painted_background
from .sourcelint import LINT

# What axe returns: violations as [rule, target, help], and the selectors of elements whose contrast it
# could not judge (background image or gradient).
_RUN = """() => axe.run(document, {runOnly: {type: 'tag', values: %s}, resultTypes: ['violations', 'incomplete']})
    .then(r => ({
        violations: r.violations.map(v => v.nodes.map(n => [v.id, (n.target || []).join(' '), v.help])).flat(),
        unjudged: r.incomplete.filter(v => /^color-contrast/.test(v.id)).flatMap(v => v.nodes.map(n => (n.target || []).join(' '))),
    }))"""
AXE_TARGET_SIZE = 24  # the size axe's target-size rule asks for (WCAG 2.5.8)
SETTLE_TRIES = 10
SETTLE_MS = 100


AXE_SCRIPT = LINT / "node_modules" / "axe-core" / "axe.min.js"  # pinned in lint/package.json


def axe_installed():
    """Checks that the axe-core script is installed, and prints how to install it if it is missing."""
    if AXE_SCRIPT.exists():
        return True
    complain("axe-core is not installed: run `npm ci --prefix tools/screen-check/lint`")
    return False


def axe_source(run):
    """The axe-core script, read once from the pinned npm package."""
    if run.axe_source is None:
        run.axe_source = AXE_SCRIPT.read_text(encoding="utf-8")
    return run.axe_source


def tags_for(place):
    """The axe rule sets for a screen: AXE_TAGS, with AAA contrast added in the contrast theme."""
    return AXE_TAGS + (["wcag2aaa"] if place.theme == "contrast" else [])


class AxeResult(NamedTuple):
    """The results of one axe run. If axe could not judge an element's contrast, `unjudged` holds the element's selector."""

    violations: set
    unjudged: list


def analyze(run, page, place):
    """Runs axe. The violations are ("axe:<rule>", "<target> <help>") pairs."""
    if not run.report.wants("axe", "pixel-contrast"):
        return AxeResult(set(), [])
    settle(page)
    page.evaluate(axe_source(run))
    with painted_background(page):
        found = page.evaluate(_RUN % json.dumps(tags_for(place)))
    violations = {
        ("axe:" + rule, f"{target} {help_text}")
        for rule, target, help_text in found["violations"]
        if not under_chrome_only(page, rule, target)
    }
    return AxeResult(violations, found["unjudged"])


def under_chrome_only(page, rule, target):
    """True if only a pinned bar makes axe report a control as too small.

    When a person scrolls, part of a control can end up under the top bar, the
    tab bar, or the pinned emergency stop strip. If the whole control is large
    enough and nothing except pinned bars covers it, the screen check ignores
    the report from axe. If a control inside one of those bars is too small, the
    screen check still reports it. The Alfa check follows the same rule.
    """
    return rule == "target-size" and js(page, f"coveredOnlyByChrome({json.dumps(target)}, {AXE_TARGET_SIZE})")


def settle(page):
    """Waits until the theme and any transitions have finished, so axe reads final colors."""
    page.evaluate("() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))")
    for _ in range(SETTLE_TRIES):
        if not js(page, "animating()"):
            return
        page.wait_for_timeout(SETTLE_MS)
