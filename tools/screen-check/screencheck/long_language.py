"""Layout checks again with other shapes of text, before translation files exist (pseudo-localization).

Four shapes. Long text and right-to-left come from the pseudo-localization library (pinned in
lint/package.json). Its "accented" strategy swaps every letter for an accented one. Each text is then
lengthened as translation lengthens it (short labels to three times, running text by a third; see
TRANSLATION_GROWTH in js/rules.js). The library's "bidi" strategy writes each text right to left, with the
page's `dir` set to `rtl` so the layout mirrors. The library has no short or tall shape, so those two are
ours: short (each text is one to three CJK characters) and tall (stacked marks above and below the letters,
as Thai has). The layout checks run again at phone widths for each shape, and a finding names the shape
that caused it.
"""

import re
import urllib.parse
from itertools import product

from .checklist import LAYOUT_CHECKS
from .output import complain
from .report import Place
from .session import bool_js, each_view, js
from .sizes import is_phone
from .sourcelint import LINT

SIZES = ("360", "412")
# (name shown in problem lines, the page call that reshapes the text, the checks judged on the result)
PASSES = (
    ("long text, pseudo-localized", "pseudoLocalize('accented')", LAYOUT_CHECKS),
    # this pass judges only control sizes and, below, text drawn as empty boxes
    ("short text, CJK", "pseudoShortText()", {"touch-target"}),
    # the added marks are not words, so only whether they are cut off vertically is judged
    ("tall text, stacked marks", "pseudoTallText()", {"clipped"}),
    ("right to left, pseudo-localized", "pseudoLocalize('bidi')", LAYOUT_CHECKS),
)

LIBRARY = LINT / "node_modules" / "pseudo-localization" / "dist"
LIBRARY_FILES = ("localize.js",)
# The library is an ES module; the page imports it from this path, which the browser context serves.
ROUTE = "/__screen-check/pseudo-localization/"
LOADER = f"import {{ pseudoLocalizeString }} from '{ROUTE}localize.js'; window.__scPseudo = pseudoLocalizeString;"


def pseudo_installed():
    """Checks that the pinned pseudo-localization library is installed, and prints how to install it if it is missing."""
    if (LIBRARY / "localize.js").exists():
        return True
    complain("pseudo-localization is not installed: run `npm ci --prefix tools/screen-check/lint`")
    return False


def serve_library(ctx):
    """Makes the browser context answer ROUTE with the library's files, whatever host the page is on."""

    def fulfill(route):
        name = urllib.parse.urlparse(route.request.url).path.removeprefix(ROUTE)
        if name not in LIBRARY_FILES:
            route.abort()
            return
        route.fulfill(path=str(LIBRARY / name), content_type="text/javascript")

    ctx.route(f"**{ROUTE}*", fulfill)


def load_library(page):
    """Loads pseudo-localization into the page (see LOADER) and waits until it is ready."""
    page.add_script_tag(type="module", content=LOADER)
    page.wait_for_function("() => window.__scPseudo")


def problems_now(page, phone, checks):
    """The problems on the page now that these checks find, as (check, text) pairs."""
    found = js(page, f"scan({bool_js(phone)})")["problems"] + js(page, "inkClippedProblems()")
    return {(check, msg) for check, msg in found if check in checks | {"ink-clipped"}}


def cause_of(check, msg):
    """A problem without the text in quotes, so it is the same problem before and after the text changes."""
    return (check, re.sub(r'"[^"]*"', '""', msg))


def new_when_reshaped(page, phone, call, checks):
    """The problems that appear once the text is reshaped; the short shape also reports CJK drawn as boxes."""
    before = {cause_of(*p) for p in problems_now(page, phone, checks)}
    if call.startswith("pseudoLocalize"):
        load_library(page)
    js(page, call)
    page.wait_for_timeout(150)
    found = sorted(p for p in problems_now(page, phone, checks) if cause_of(*p) not in before)
    if call.startswith("pseudoShort") and js(page, "cjkShowsAsBoxes()"):
        found.append(("tofu", "CJK text is drawn as empty boxes: no font with CJK glyphs is available"))
    return found


def check_long_language(run, target, views, look):
    """[long-language]: what breaks when text is long, short, tall, or right to left."""
    for size, (name, call, checks) in product(SIZES, PASSES):
        with run.browsing(size, "light", look) as ctx:
            serve_library(ctx)
            for page, here in each_view(run, ctx, target, Place(target.name, size, "light", look), views):
                found = new_when_reshaped(page, is_phone(size), call, checks)
                run.report.add_all(here, [("long-language", f"[{check}] {msg} ({name})") for check, msg in found])
