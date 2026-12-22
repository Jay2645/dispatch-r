"""[swipe-scroll]: a finger dragged anywhere over the content must scroll either the page or a sideways scroller near it."""

from .session import js

GRID = (3, 6)  # columns and rows of start points for the up-and-down swipes
SWIPE_PIXELS = 160  # how far each swipe drags
SWIPE_STEPS = 10  # touch moves per swipe
STEP_MS = 16  # between moves, so the swipe is about a frame per move
SETTLE_MS = 250  # the longest wait for the page to scroll after a swipe
POLL_MS = 25  # how often it looks whether the page has scrolled yet
SIDEWAYS_POINTS = 3  # columns and rows of start points over each sideways scroller's area
MAX_REPORTED = 6  # blocked start points named per view, so one big dead panel is not a hundred lines


def swipe(page, client, x, y, dx, dy):
    """A touch drag from (x, y) by (dx, dy) sent through the browser's input pipeline (negative moves the content up or left).

    Input.synthesizeScrollGesture was tried first; in headless Chromium its touch gesture fires a touch start
    and end but never scrolls anything, so the drag is sent as touch start, a series of moves, and touch end.
    """
    client.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [{"x": x, "y": y}]})
    for step in range(1, SWIPE_STEPS + 1):
        point = {"x": x + dx * step / SWIPE_STEPS, "y": y + dy * step / SWIPE_STEPS}
        client.send("Input.dispatchTouchEvent", {"type": "touchMove", "touchPoints": [point]})
        page.wait_for_timeout(STEP_MS)
    client.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})


def scrolled_past(page, probe, before):
    """Whether `probe` (a script giving a scroll position) goes above `before` within SETTLE_MS of a swipe."""
    for _ in range(SETTLE_MS // POLL_MS):
        page.wait_for_timeout(POLL_MS)
        if js(page, probe) > before:
            return True
    return False


def check_swipe_scroll(run, page, place):
    """Swipes up and down over a grid on a tall view, and sideways over each sideways scroller's area."""
    if not run.report.wants("swipe-scroll"):
        return
    client = page.context.new_cdp_session(page)
    try:
        check_vertical(run, page, client, place)
        check_sideways(run, page, client, place)
    finally:
        client.detach()
        js(page, "scrollToTop()")


def check_vertical(run, page, client, place):
    height = page.evaluate("document.documentElement.scrollHeight - window.innerHeight")
    if height <= SWIPE_PIXELS:
        return
    blocked = []
    for x, y in js(page, f"swipeGrid({GRID[0]}, {GRID[1]})"):
        page.evaluate("window.scrollTo(0, 0)")
        if js(page, f"isDragSurface({x}, {y})"):
            continue
        probe = f"scrollSum({x}, {y}, 'y')"
        before = js(page, probe)
        swipe(page, client, x, y, 0, -SWIPE_PIXELS)
        if not scrolled_past(page, probe, before):
            blocked.append(js(page, f"swipeBlocker({x}, {y})"))
    for what in sorted(set(blocked))[:MAX_REPORTED]:
        run.report.add(place, "swipe-scroll", f"swiping up over this does not scroll the page: {what}")


def sideways_points(page, index):
    """Start points over the area around sideways scroller `index`, as the page would draw them now."""
    box = js(page, f"prepareScroller({index})")
    if not box or box["bottom"] - box["top"] < 1:
        return []
    width, height = box["right"] - box["left"], box["bottom"] - box["top"]
    return [
        (box["left"] + (column + 0.5) * width / SIDEWAYS_POINTS, box["top"] + (row + 0.5) * height / SIDEWAYS_POINTS)
        for row in range(SIDEWAYS_POINTS)
        for column in range(SIDEWAYS_POINTS)
    ]


def blocked_sideways(page, client, index):
    """What is under each start point from which a sideways swipe did not move scroller `index`."""
    blocked = []
    for x, y in sideways_points(page, index):
        js(page, f"prepareScroller({index})")  # back to the start, in view
        if js(page, f"isDragSurface({x}, {y})"):
            continue
        swipe(page, client, x, y, -SWIPE_PIXELS, 0)
        if not scrolled_past(page, f"scrollerLeft({index})", 0):
            blocked.append(js(page, f"swipeBlocker({x}, {y})"))
    return blocked


def check_sideways(run, page, client, place):
    for area in js(page, "sidewaysAreas()"):
        for what in sorted(set(blocked_sideways(page, client, area["index"])))[:MAX_REPORTED]:
            run.report.add(place, "swipe-scroll", f"swiping sideways over this does not move {area['name']}: {what}")
