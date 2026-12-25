"""[alfa]: Runs Siteimprove Alfa's ACT rules for focus, target size, and text spacing.

Alfa is pinned in lint/package.json. It tests a page against the W3C ACT rules. Alfa reads the CSS of the page
to find out how each control will look when it has the focus. Alfa can check the focus style of every control
at once. In a browser, we would have to move the focus to each control in turn.

lint/alfa.mjs runs Alfa in Node (https://nodejs.org/). It starts a second copy of the Chromium
(https://www.chromium.org/) that the other checks use. A page can have more than one look. In each look, Alfa
checks every view at two widths: 412 and 1280 pixels. Each finding prints as `alfa:sia-r<n>`.

We also have our own checks for focus, target size, and text spacing. Our checks find problems that Alfa misses:

- R65 accepts any change of text color as a focus indicator, and cannot see a focus style set by script. Our
  `focus` check compares how a control looks before and after a Tab press reaches it.
- R111 skips every control inside a line of text. When Alfa reads a view, the menus and dialogs are closed.
  Our `touch-target` check opens each menu and dialog, and reports every control under 44px wide or high.
  Links inside a line of text may be smaller.
- R91 to R93 judge only `!important` in style attributes. Our `text-spacing` check spreads the text out
  as far as WCAG asks. It then looks for words that are cut off or cover each other.
"""

import json
import shutil
import subprocess

from .output import complain
from .report import Place
from .session import CALL
from .sizes import dims, is_phone
from .sourcelint import LINT

SCRIPT = LINT / "alfa.mjs"
RULES = (
    "R65",  # focus visible (2.4.7)
    "R111",  # target size 44 by 44 (2.5.5), the size this project asks for
    "R113",  # target size 24 by 24 or spaced (2.5.8)
    "R91",  # letter spacing in a style attribute is not !important (1.4.12)
    "R92",  # word spacing in a style attribute is not !important (1.4.12)
    "R93",  # line height in a style attribute is not !important (1.4.12)
)
# R65 never fails by itself: when it finds no style that changes on focus, it asks a person. That question
# is the finding.
ASKED_MEANS_FAIL = ("sia-r65",)
# When a person scrolls, part of a control can end up under pinned chrome (the
# top bar, the job bar, or the emergency stop strip). One of these rules can
# then report the control as too small. If the whole control is large enough,
# the screen check ignores that failure. The number beside each rule is the size
# that the rule asks for. axe.under_chrome_only does the same for axe's
# target-size.
CHROME_EXEMPT = {"sia-r111": 44, "sia-r113": 24}
SIZES = ("412", "1280")
TIMEOUT_SECONDS = 900


def alfa_installed():
    """Checks that node and the pinned Alfa packages are installed, and prints the install command if anything is missing."""
    if shutil.which("node") and (LINT / "node_modules" / "@siteimprove" / "alfa-rules").exists():
        return True
    complain("alfa is not installed: needs node and `npm ci --prefix tools/screen-check/lint`")
    return False


def alfa_input(run, target, views, look):
    """What lint/alfa.mjs is given: the page, its views, the sizes, the look's settings, and the rules."""
    return {
        "url": target.url,
        "views": sorted(views),
        "sizes": [[size, *dims(size), is_phone(size)] for size in SIZES],
        "storage": run.storage("light", look),
        "rules": list(RULES),
        "askedMeansFail": list(ASKED_MEANS_FAIL),
        "chromeExempt": CHROME_EXEMPT,
        "call": CALL,
        "chromium": run.browser.browser_type.executable_path,  # the build that the other checks use
    }


def run_alfa(payload):
    """lint/alfa.mjs's findings: [size, view, rule, element, message] lists; rule "error" for a view it failed on."""
    run = subprocess.run(  # noqa: S603 - our script, with the pinned Alfa
        ["node", str(SCRIPT)],  # noqa: S607 - node from the PATH, as the source lint uses it
        input=json.dumps(payload),
        capture_output=True,
        text=True,
        check=False,
        timeout=TIMEOUT_SECONDS,
        cwd=LINT,
    )
    if run.returncode:
        raise RuntimeError(f"alfa exited {run.returncode}: {run.stderr.strip()[-300:]}")
    return json.loads(run.stdout)


def check_alfa(run, target, views, place):
    """Runs Alfa on every view of the page in one look, and adds what fails as `alfa:<rule>`."""
    try:
        found = run_alfa(alfa_input(run, target, views, place.look))
    except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as error:
        run.report.add(place.on_view("#all"), "tool-error", f"alfa could not run: {str(error)[:200]}")
        return
    for size, view, rule, element, message in found:
        here = Place(target.name, size, "light", place.look, view)
        if rule == "error":
            run.report.add(here, "tool-error", f"alfa could not check this view: {message[:200]}")
            continue
        run.report.add(here, f"alfa:{rule}", f"{element} {message}")
