"""Layout checks again with Roboto, the font an Android phone shows for the system font, at the
normal text size, at 130% (a phone's larger text setting), and at 200% (the largest it offers).

A desktop browser draws system-ui with another font, and a phone owner may have made the text bigger, so
a word that fits here can split on a phone.
The font file is downloaded once into the user's cache (never into the repository) and checked
against a known hash. If it cannot be had, the run says so as a tool error and goes on without this check.
"""

import base64
import hashlib
import os
import re
import urllib.request
from itertools import product
from pathlib import Path

from .checklist import LAYOUT_CHECKS
from .report import Place
from .session import bool_js, each_view, js, js_with
from .sizes import is_phone

# Roboto (SIL Open Font License) from the Google Fonts repository, at a fixed commit.
ROBOTO_URL = (
    "https://raw.githubusercontent.com/google/fonts/1c627bfa375fc51cf86fabeca4f6e08a95f0aa5c/ofl/roboto/"
    "Roboto%5Bwdth%2Cwght%5D.ttf"
)
ROBOTO_SHA256 = "d7598e12c5dbef095ff8272cfc55da0250bd07fbdecbac8a530b9b277872a134"
PHONE_SIZES = ("360", "412")
TEXT_SCALES = (1.0, 1.3, 2.0)  # normal text, a larger text setting, and the largest an Android phone offers
THEMES = ("light", "contrast")
FONT_NAME = "ScRoboto"
STYLE = (
    '@font-face {{font-family: "{name}"; src: url(data:font/ttf;base64,{data}) format("truetype");'
    ' font-weight: 100 900; font-stretch: 75% 100%}} [data-sc-font] {{font-family: "{name}" !important}}'
)


def roboto_file():
    """The Roboto font file in the user's cache, downloaded first if it is not there."""
    cache = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "screencheck"
    path = cache / "Roboto.ttf"
    if not path.exists():
        data = urllib.request.urlopen(ROBOTO_URL, timeout=60).read()
        if hashlib.sha256(data).hexdigest() != ROBOTO_SHA256:
            raise OSError("the Roboto font file does not match its known hash")
        cache.mkdir(parents=True, exist_ok=True)
        partial = path.with_name(f"Roboto.{os.getpid()}.part")  # each worker writes its own, then swaps it in whole
        partial.write_bytes(data)
        os.replace(partial, path)
    return path


def layout_problems(page, phone):
    """The layout problems on the page now, as (check, text) pairs."""
    found = js(page, f"scan({bool_js(phone)})")["problems"]
    return {(check, msg) for check, msg in found if check in LAYOUT_CHECKS}


def new_with_roboto(page, phone, font_css, scale):
    """The layout problems that appear once system fonts are replaced by Roboto, at a text scale."""
    before = layout_problems(page, phone)
    page.add_style_tag(content=font_css)
    js_with(page, "markGenericFonts", FONT_NAME)
    if scale != 1.0:
        js_with(page, "scaleText", scale)
    page.evaluate("document.fonts.ready.then(() => true)")
    found = layout_problems(page, phone) - before
    return sorted(f for f in found if scale == 1.0 or "drawn text" not in f[1])


def root_cause(check, msg):
    """What a problem is about, ignoring numbers, so the same cause on many views is one cause."""
    return (check,) if check == "sideways" else (check, re.sub(r"\d+", "N", msg))


def count_cause(causes, here, check, msg):
    """Notes a problem under its cause: {cause: [first place, first text, how many times seen]}."""
    found = causes.setdefault(root_cause(check, msg), [here, f"[{check}] {msg}", 0])
    found[2] += 1


def more_places(count):
    """The words that say a problem was seen in `count` places, or nothing for one."""
    return f" and {count - 1} more places" if count > 1 else ""


def collect_causes(run, ctx, target, setup, views):
    """Problems found with Roboto on every view of a page, once per cause: {cause: [place, text, count]}."""
    place, font_css, scale = setup
    causes = {}
    for page, here in each_view(run, ctx, target, place, views):
        for check, msg in new_with_roboto(page, is_phone(place.size), font_css, scale):
            count_cause(causes, here, check, msg)
    return causes


def check_phone_font(run, target, views, look):
    """[phone-font]: cut off, overlapping, past the edge, or broken words that appear with Roboto."""
    try:
        font = roboto_file().read_bytes()
    except OSError as error:  # no network, or a file that does not match its hash
        run.report.add(Place(target.name, "all", "any", look, "#all"), "tool-error", f"no Roboto font: {error}")
        return
    font_css = STYLE.format(name=FONT_NAME, data=base64.b64encode(font).decode())
    for size, theme, scale in product(PHONE_SIZES, THEMES, TEXT_SCALES):
        with run.browsing(size, theme, look) as ctx:
            start = Place(target.name, size, theme, look)
            causes = collect_causes(run, ctx, target, (start, font_css, scale), views)
        note = f" (Roboto, text at {scale * 100:.0f}%)"
        for here, msg, count in causes.values():
            run.report.add(here, "phone-font", f"{msg}{note}{more_places(count)}")
