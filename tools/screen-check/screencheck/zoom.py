"""Layout again at 200% zoom, and with the WCAG text spacing applied."""

from .checklist import LAYOUT_CHECKS
from .report import Place
from .session import bool_js, each_view, js
from .sizes import is_phone

# WCAG 1.4.12 text spacing.
SPACING = "*{line-height:1.5 !important;letter-spacing:.12em !important;word-spacing:.16em !important} p{margin-bottom:2em !important}"
ZOOMED_WINDOW = "640x450"  # a 1280px window at 200% zoom shows 640 CSS pixels
ZOOMED_LABEL = "1280@200%"


def layout_problems(page, phone):
    """The layout problems on the page now, as (check, text) pairs."""
    found = js(page, f"scan({bool_js(phone)})")["problems"]
    return [(check, msg) for check, msg in found if check in LAYOUT_CHECKS]


def spacing_problems(page, phone):
    """The layout problems that appear once WCAG text spacing is applied."""
    before = set(layout_problems(page, phone))
    page.add_style_tag(content=SPACING)
    page.wait_for_timeout(100)
    return [p for p in layout_problems(page, phone) if p not in before]


def check_reflow(run, target, views, look):
    """[reflow]: nothing clipped or sideways at 200% zoom."""
    start = Place(target.name, "1280", "light", look)
    with run.browsing(ZOOMED_WINDOW, "light", look) as ctx:
        for page, here in each_view(run, ctx, target, start, views):
            found = layout_problems(page, False)
            run.report.add_all(here.with_size(ZOOMED_LABEL), [("reflow", f"[{c}] {m}") for c, m in found])


def check_text_spacing(run, target, views, look):
    """[text-spacing]: nothing newly clipped or overlapping with WCAG text spacing applied."""
    for size in ("412", "1280"):
        with run.browsing(size, "light", look) as ctx:
            for page, here in each_view(run, ctx, target, Place(target.name, size, "light", look), views):
                found = spacing_problems(page, is_phone(size))
                run.report.add_all(here, [("text-spacing", f"[{c}] {m}") for c, m in found])
