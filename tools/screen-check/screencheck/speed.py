"""Speed on a slow phone: render time, frame times in a fling, long tasks in a fling, and how fast a tap is answered.
The emergency stop has a shorter limit than the other controls.

The CPU is slowed four times at a phone width. Run it alone (one job): other work on the
machine would slow the page and make every number worse.
"""

import json
from statistics import median

from .report import Place
from .session import bool_js, js, js_with, wait_for_text

THROTTLE = 4
# The budgets, in milliseconds, with the CPU throttled.
RENDER_BUDGET_MS = 300  # from navigation until the page stops changing
# If another program is busy, one load of a fast page can take too long. If the first load takes too long, the check
# loads the page two more times. The check then compares the median of the three load times with the budget.
LOADS = 3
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


def settling_time(load):
    """Returns how many milliseconds the page takes to stop changing.

    `load` loads the page once and returns how long that took. If the first load takes longer than RENDER_BUDGET_MS, this
    function loads the page two more times. The function then returns the median of the three load times.
    """
    first = load()
    if first <= RENDER_BUDGET_MS:
        return first
    return median([first, *(load() for _ in range(LOADS - 1))])


def cold_load(run, target, place):
    """Loads the view in a new browser context. A new context starts with an empty cache and no cookies."""
    with run.browsing("412", "light", place.look) as ctx:
        return js_with(slow_page(ctx, target, place), "settled", SETTLE_LIMIT_MS)


def check_render_and_scroll(run, ctx, target, place):
    """Reports a view that is slow to settle or that is busy for too long while it is scrolled."""
    report = run.report
    settled = settling_time(lambda: cold_load(run, target, place))
    if settled > RENDER_BUDGET_MS:
        report.add(
            place,
            "slow",
            f"took {settled:.0f}ms to settle with the CPU slowed {THROTTLE} times (budget {RENDER_BUDGET_MS})",
        )
    page = slow_page(ctx, target, place)
    js_with(page, "settled", SETTLE_LIMIT_MS)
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
            check_render_and_scroll(run, ctx, target, place)
            for tap in TAPS:
                check_tap(ctx, target, place, run.report, tap)
