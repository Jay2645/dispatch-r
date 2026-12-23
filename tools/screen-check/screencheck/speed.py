"""Speed on a slow phone: render time, frame times in a fling, long tasks in a fling, and how fast a tap is answered.
The emergency stop has a shorter limit than the other controls.

The CPU is slowed four times at a phone width. Run it alone (one job): other work on the
machine would slow the page and make every number worse.
"""

import json

from .report import Place
from .session import bool_js, js, js_with, wait_for_text

THROTTLE = 4
# The budgets, in milliseconds, with the CPU throttled.
RENDER_BUDGET_MS = 300  # from navigation until the page stops changing
LONG_TASK_BUDGET_MS = 100  # the longest stretch the page is busy while it is scrolled
# (every frame of a fling must also come within FRAME_BUDGET_MS)
TAP_BUDGET_MS = 200  # a tap, until the next frame shows its result
ESTOP = "emergency stop"
ESTOP_BUDGET_MS = 50  # the emergency stop must answer faster than anything else
FLING_START_PX = 120  # pixels moved in the first frame
FLING_DECAY = 0.95  # the page slows down: each frame moves it 95% as far as the frame before
FLING_FRAMES = 90  # about a second and a half
FRAME_BUDGET_MS = 33
SETTLE_LIMIT_MS = 5000
FRAMES_SKIPPED = 3  # the first frames of any run are slow while the page warms up
# The tool taps one button, one link, and so on in each view. A few taps are enough to find a slow handler.
# Each entry is (name, selector, budget in milliseconds).
TAPS = (
    ("button", "button:not([data-estop])", TAP_BUDGET_MS),
    ("link", "a[href]", TAP_BUDGET_MS),
    ("tab", "[role=tab]", TAP_BUDGET_MS),
    ("menu item", "[role=menuitem]", TAP_BUDGET_MS),
    ("field", "input:not([type=hidden]), select, textarea", TAP_BUDGET_MS),
    (ESTOP, "[data-estop]", ESTOP_BUDGET_MS),
)


def slow_page(ctx, target, place):
    """A page of the view that loads with the CPU slowed down."""
    page = ctx.new_page()
    ctx.new_cdp_session(page).send("Emulation.setCPUThrottlingRate", {"rate": THROTTLE})
    page.goto(target.url + place.view)
    return page


def check_render_and_scroll(ctx, target, place, report):
    """Reports a view that is slow to settle or that is busy for too long while it is scrolled."""
    page = slow_page(ctx, target, place)
    settled = js_with(page, "settled", SETTLE_LIMIT_MS)
    if settled > RENDER_BUDGET_MS:
        report.add(
            place,
            "slow",
            f"took {settled:.0f}ms to settle with the CPU slowed {THROTTLE} times (budget {RENDER_BUDGET_MS})",
        )
    longest, frames = js_with(page, "fling", [FLING_START_PX, FLING_DECAY, FLING_FRAMES])
    if longest > LONG_TASK_BUDGET_MS:
        report.add(place, "slow", f"a {longest:.0f}ms task while scrolling (budget {LONG_TASK_BUDGET_MS})")
    late = [t for t in frames[FRAMES_SKIPPED:] if t > FRAME_BUDGET_MS]
    if late:
        report.add(
            place, "slow", f"{len(late)} frames over {FRAME_BUDGET_MS}ms while flinging, the worst {max(late):.0f}ms"
        )
    page.close()


def check_tap(ctx, target, place, report, tap):
    """Opens the page with a slow CPU and taps one control. If the screen takes too long to change, reports the tap."""
    control, selector, budget = tap
    page = slow_page(ctx, target, place)
    wait_for_text(page)
    pos = js(page, f"tapTarget({json.dumps(selector)}, {bool_js(control == ESTOP)})")
    if pos:
        page.mouse.click(*pos)
        js(page, "afterTap()")
        took = page.evaluate("window.__scInp || 0")  # the interaction time web-vitals measured
        if took > budget:
            report.add(
                place,
                "slow",
                f"after tapping the {control}, the screen took {took:.0f}ms to change (budget {budget}ms)",
            )
    page.close()


def check_speed(run, target, views, look):
    """[slow]: every view settles, scrolls, and answers taps within budget, on a slow phone."""
    with run.browsing("412", "light", look) as ctx:
        for view in sorted(views):
            place = Place(target.name, "412", "light", look, view)
            check_render_and_scroll(ctx, target, place, run.report)
            for tap in TAPS:
                check_tap(ctx, target, place, run.report, tap)
