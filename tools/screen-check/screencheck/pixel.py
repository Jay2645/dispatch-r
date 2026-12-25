"""Contrast of text over a background image or gradient, measured from pixels.

axe cannot judge text over an image, so each such text is photographed with its
own text made transparent. The contrast is that of the text color against the
worst 3% of the background pixels under it (WORST_FRACTION).
"""

import base64
import json

from playwright.sync_api import Error as PlaywrightError

from .session import js, js_with

# Hides all the text on the page, including the hints in empty text fields and the words in SVG drawings. Borders and
# icons often take their color from the text. If this style changed `color`, the borders and icons would disappear with
# the letters.
HIDE_LETTERS = """*, *::before, *::after, *::placeholder {-webkit-text-fill-color: transparent !important;
text-shadow: none !important; -webkit-text-stroke: 0 !important}
svg text, svg tspan, svg textPath {fill: transparent !important; stroke: none !important}"""
# Also hides underlines and everything else that takes its color from the text.
HIDE_ALL_TEXT = (
    HIDE_LETTERS
    + "*, *::before, *::after, *::placeholder {color: transparent !important; text-decoration: none !important}"
)
NEEDS = {  # (large text, contrast theme) -> the ratio required
    (False, False): 4.5,
    (True, False): 3.0,
    (False, True): 7.0,
    (True, True): 4.5,
}
# The check sorts the background pixels by contrast, with the worst pixels first.
# It skips this share of the pixels and uses the contrast of the next pixel. Thin
# ruled lines cover only a few percent of a box (a 1px line every 24px is 4%). If
# the share were a tenth, the check would miss those lines.
WORST_FRACTION = 0.03


def strips_without_text(page, full_page):
    """Pictures of the page with all text hidden, as [(png, top)] strips. None if one cannot be taken.

    full_page False gives the window as it is now (for bars pinned to the window).
    """
    style = page.add_style_tag(content=HIDE_ALL_TEXT)
    js(page, "hideAllText()")
    try:
        if not full_page:
            return [(page.screenshot(timeout=5000, animations="disabled", scale="css"), 0)]
        # Window-sized pictures at each scroll position: a full-page picture resizes the window, which
        # changes anything sized by the window's height (and the scrollbar), so the text would move.
        height, window = page.evaluate("[document.documentElement.scrollHeight, window.innerHeight]")
        strips = []
        for top in range(0, max(height - 1, 1), max(window - 1, 1)):
            page.evaluate(f"window.scrollTo(0, {top})")
            # Firefox (https://www.firefox.com/) can scroll to a fraction of a pixel, but a picture has only whole pixels.
            actual = page.evaluate("Math.round(window.scrollY)")
            strips.append((page.screenshot(timeout=10000, animations="disabled", scale="css"), actual))
        page.evaluate("window.scrollTo(0, 0)")
        return strips
    except PlaywrightError:
        return None
    finally:
        js(page, "restoreText()")
        style.evaluate("e => e.remove()")


def ratios_from(scratch, strips, candidates):
    """The contrast of each candidate's color against the background pixels at its rectangles."""
    encoded = [[base64.b64encode(png).decode(), top] for png, top in strips]
    items = [{"rects": item["rects"], "color": item["color"]} for item in candidates]
    return js_with(scratch, "worstAroundText", [encoded, items, WORST_FRACTION])


def strips_for(page, pinned):
    """Pictures for text in bars pinned to the window (pinned) or for the rest of the page.

    The rest is photographed as a whole page with the bars hidden, so a bar does not cross it.
    """
    if pinned:
        return strips_without_text(page, full_page=False)
    js(page, "setBarsVisible(false)")
    try:
        return strips_without_text(page, full_page=True)
    finally:
        js(page, "setBarsVisible(true)")


def measure_group(page, scratch, candidates, pinned):
    """Ratios for the candidates that are (or are not) in bars pinned to the window; None if no picture."""
    strips = strips_for(page, pinned)
    if strips is None:
        return None
    return ratios_from(scratch, strips, candidates)


def measure_candidates(page, candidates):
    """Contrast ratios for candidates (see check_pixel_contrast), or None if no picture could be taken."""
    ratios = [None] * len(candidates)
    scratch = page.context.new_page()
    try:
        for pinned in (True, False):
            wanted = [n for n, item in enumerate(candidates) if item["pinned"] == pinned]
            found = measure_group(page, scratch, [candidates[n] for n in wanted], pinned) if wanted else []
            if found is None:
                return None
            for n, ratio in zip(wanted, found, strict=True):
                ratios[n] = ratio
    finally:
        scratch.close()
    return ratios


def judge(run, page, place, check, candidates):
    """(candidate, ratio) for each candidate measured from pixels; what could not be measured is reported."""
    if not candidates:
        return []
    ratios = measure_candidates(page, candidates)
    if ratios is None:
        run.report.add(place, "tool-error", f"{check}: no picture of the page could be taken, so nothing was measured")
        return []
    judged = []
    for item, measured in zip(candidates, ratios, strict=True):
        ratio = measured if item.get("ratio") is None else item["ratio"]
        if ratio is None:  # the tool could not measure it, so the page may be fine
            run.report.add(place, "cut-short", f"{check}: no background could be seen under {item['label']}")
            continue
        judged.append((item, ratio))
    return judged


def check_field_edges(run, page, place):
    """[field-edge]: a person must be able to see an empty text field.

    The border or the fill needs 3:1 contrast with what is around the field.
    """
    if not run.report.wants("field-edge"):
        return
    found = js(page, "fieldEdges()")
    run.report.add_all(place, found["problems"])
    for item, ratio in judge(run, page, place, "field-edge", found["candidates"]):
        if ratio < item["need"]:
            run.report.add(
                place,
                "field-edge",
                f"{item['label']}: its edge is {ratio:.2f}:1 against the background image around it (needs {item['need']})",
            )


def check_pixel_contrast(run, page, place, unjudged):
    """[pixel-contrast]: text over an image or a gradient must be easy to read. axe skips some other
    text because it cannot work out the contrast, so this check measures that text as well."""
    if not run.report.wants("pixel-contrast"):
        return
    found = js(page, f"pixelCandidates({json.dumps(unjudged)})")
    for label in found["unmeasurable"]:
        run.report.add(
            place, "pixel-contrast", f"axe could not judge the contrast of {label} and it has no text to measure"
        )
    unseen = (
        (found["outOfSight"], "scrolled out of sight in their boxes"),
        (found["covered"], "under something drawn over them"),
    )
    for labels, where in unseen:
        if labels:  # texts that could not be measured are grouped by the reason, one line per group
            run.report.add(
                place,
                "cut-short",
                f"pixel-contrast: {len(labels)} texts {where} were not measured (first: {labels[0]})",
            )
    for item, ratio in judge(run, page, place, "pixel-contrast", found["candidates"]):
        need = NEEDS[(item["large"], place.theme == "contrast")]
        if ratio < need:
            run.report.add(
                place, "pixel-contrast", f"{ratio:.2f}:1 against the background image (needs {need}): {item['label']}"
            )
