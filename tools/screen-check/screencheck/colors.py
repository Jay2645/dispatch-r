"""Checks a page in forced colors and as color-blind people see it."""

import base64
import json
from itertools import combinations

from playwright.sync_api import Error as PlaywrightError

from .report import Place
from .session import js, js_with

DEFICIENCIES = ["protanopia", "deuteranopia", "tritanopia", "achromatopsia"]
# Lightness runs from 0 to 255. If the average lightness of two states differs
# by less than this, the check reports that the states look alike.
LUMA_MIN_DIFF = 12


def shot(target):
    """A screenshot of an element.

    Raises a PlaywrightError if the element keeps moving or cannot be shown.
    """
    return target.screenshot(timeout=3000, animations="disabled")


def forced_page(run, ctx, target, place):
    """A fresh page of the view with forced colors on."""
    page = run.open(ctx, target, place)
    page.emulate_media(forced_colors="active")
    page.wait_for_timeout(100)
    return page


def toggle_looks_same(page, control):
    """True if a toggle control looks the same before and after a click. None if it cannot be tried."""
    selector = f'[data-control="{control}"]'
    element = page.query_selector(selector)
    if not element or not element.is_visible():
        return None
    before = shot(element)
    element.click(timeout=3000)
    page.wait_for_timeout(150)
    element = page.query_selector(selector)
    return bool(element and element.is_visible() and shot(element) == before)


def check_forced_colors(run, ctx, target, place):
    """[forced-colors]: every control has a boundary. A toggle's two states look different."""
    if not run.report.wants("forced-colors"):
        return
    page = forced_page(run, ctx, target, place)
    run.report.add_all(place, js(page, "boundaries()"))
    for control in js(page, "toggles()"):
        try:
            same = toggle_looks_same(page, control)
        except PlaywrightError as error:
            run.report.add(
                place, "tool-error", f"could not try {control} with forced colors: {str(error).splitlines()[0][:100]}"
            )
            same = None
        if same:
            run.report.add(place, "forced-colors", f"{control} looks the same in both states")
        if same is not None:
            page = run.fresh(page, ctx, target, place)
            page.emulate_media(forced_colors="active")
    for pair in js(page, "choicePairs()"):
        if js(page, f"choiceLooksSame({json.dumps(pair)})"):
            run.report.add(
                place, "forced-colors", f"{pair[0]} (chosen) is drawn like {pair[1]} (not chosen) with forced colors on"
            )
    page.close()


def lightness_of(scratch, page, states):
    """Index -> average lightness of each data-state element, as now drawn."""
    out = {}
    for index, *_ in states:
        png = shot(page.locator(f'[data-sc-i="{index}"]'))
        if png is not None:
            out[index] = js_with(scratch, "meanLuma", base64.b64encode(png).decode())
    return out


def look_alike_pairs(states, lightness):
    """Pairs of states (same tag and words, different name) whose lightness is too close."""
    for (i, name_a, tag_a, text_a), (j, name_b, tag_b, text_b) in combinations(states, 2):
        same_look = name_a != name_b and tag_a == tag_b and text_a == text_b
        if same_look and i in lightness and j in lightness and abs(lightness[i] - lightness[j]) < LUMA_MIN_DIFF:
            yield name_a, name_b


def check_color_blind(run, ctx, target, place):
    """[color-blind]: states that differ by color must differ in lightness under each color-vision simulation."""
    if not run.report.wants("color-blind"):
        return
    page = run.open(ctx, target, place)
    states = js(page, "states()")
    if len(states) > 1:
        cdp = ctx.new_cdp_session(page)
        scratch = ctx.new_page()
        for deficiency in DEFICIENCIES:
            cdp.send("Emulation.setEmulatedVisionDeficiency", {"type": deficiency})
            page.wait_for_timeout(80)
            for name_a, name_b in look_alike_pairs(states, lightness_of(scratch, page, states)):
                run.report.add(place, "color-blind", f"states {name_a} and {name_b} look alike under {deficiency}")
        scratch.close()
    page.close()


def check_forced_and_colorblind(run, target, views, look):
    """Runs both checks on every view at a phone and a desktop size."""
    for size in ("412", "1280"):
        with run.browsing(size, "light", look) as ctx:
            for view in sorted(views):
                place = Place(target.name, size, "light", look, view)
                check_forced_colors(run, ctx, target, place)
                check_color_blind(run, ctx, target, place)
