"""Opening things, clicking controls, and tabbing through a view."""

import json
import time

from .axe import analyze
from .pixel import check_pixel_contrast
from .session import bool_js, js

CLICK_WAIT_MS = 100
FRAME_MS = 34  # two frames: long enough for a transition a click started to be running
SETTLE_TRIES = 10
CLICK_TRIES = 5  # so a control has 500ms to change something
TAB_LIMIT = 80
# The click pass clicks the controls on each view and checks what opens. These
# limits set how long the pass runs, how many states it checks, and how many
# levels deep it goes. For each state, the tool has to load the page and run a
# full check. To save time, a quick run looks at fewer states than a full run. A
# quick run goes about 3 levels deep: a sheet, a choice in the sheet, and the
# next step. It takes pictures and runs axe only on the first level.
QUICK_LIMITS = {"seconds": 30, "depth": 3, "children": 3, "states": 15, "picture_depth": 1}
FULL_LIMITS = {"seconds": 120, "depth": 4, "children": 8, "states": 80, "picture_depth": 4}
MAX_TOP_CLICKS = 15  # controls clicked on a view besides the openers, in quick mode
ORDER_TOLERANCE_PX = 24
DOUBLE_TAP_GAP_MS = 50
ANIMATION_WAIT_MS = 150  # long enough for a replayed entrance animation to have started
MAX_TOGGLES = 6  # on/off controls activated on each view
MAX_TYPED_FIELDS = 4  # text fields typed in on each view
# If this many Tab presses in a row do not move the focus, the focus is trapped.
TRAP_REPEATS = 2


def wait_until_still(page):
    """Waits (up to a second) for animations and transitions to finish, so positions are final."""
    page.wait_for_timeout(FRAME_MS)
    for _ in range(SETTLE_TRIES):
        if not js(page, "animating()"):
            return
        page.wait_for_timeout(CLICK_WAIT_MS)
    page.wait_for_timeout(CLICK_WAIT_MS)


class Explorer:
    """Clicks what can be clicked on one view and checks each opened state.

    At every size and theme: each menu, picker, and data-opens control, the
    first row of each list, and a few other controls are clicked and the screen
    checked again. What controls do (on/off controls flip, typing keeps the
    focus, a card's corner works like its one control) is checked in the light
    theme only, since another theme draws the same page in other colors. In `full` mode (a few sizes only,
    as it is slow) every control is hovered and clicked to see it does
    something, announcements are checked, and every control is tabbed to.
    """

    def __init__(self, sweep, ctx, place):
        self.run, self.target, self.ctx, self.place = sweep.run, sweep.target, ctx, place
        self.report, self.phone, self.full = sweep.report, sweep.phone, sweep.full
        self.limits = QUICK_LIMITS if self.run.args.quick or not self.full else FULL_LIMITS
        self.behavior = place.theme == "light"

    def explore(self, page, known):
        """Explores the view; `known` is what the plain view already had wrong, so it is not repeated."""
        if self.full:
            self.tab_through(page)
            page = self.fresh(page)
        self.states = {js(page, "signature()"): 0}
        self.start_url = page.url
        self.deadline = time.monotonic() + self.limits["seconds"]
        self.told = False
        self.found = {}
        shown = set(js(page, "visibleControls()"))
        for control in self.controls_to_click(page):
            page = self.try_control(page, control, known, (), shown)
        if self.behavior:
            page = self.check_behavior(page)
        page.close()

    def controls_to_click(self, page):
        """Every control in `full` mode; else the openers and a few other controls."""
        if self.full:
            return js(page, "clickable()")
        openers = js(page, "openers()")
        return openers + [c for c in js(page, "clickable()") if c not in openers][:MAX_TOP_CLICKS]

    def check_behavior(self, page):
        """The checks of what controls do, which no theme changes. Returns the page as they leave it."""
        if self.full:
            for control in js(page, "announceControls()"):
                page = self.check_announcement(page, control)
            for control in js(page, "submitters()"):
                page = self.check_double_tap(page, control)
        for control in js(page, "toggleControls()")[:MAX_TOGGLES]:
            page = self.check_toggle(page, control)
        for control in js(page, "textFields()")[:MAX_TYPED_FIELDS]:
            page = self.check_typing(page, control)
        for x, y, control in js(page, "cards()"):
            page = self.click_card(page, x, y, control)
        return page

    def replay(self, page, path):
        """Opens the view again and clicks the controls of `path` in turn, to get back to a state."""
        page = self.fresh(page)
        for control in path:
            pos = js(page, f"center({json.dumps(control)})")
            if not pos:
                return page, False
            page.mouse.click(*pos)
            wait_until_still(page)
        return page, True

    def fresh(self, page):
        return self.run.fresh(page, self.ctx, self.target, self.place)

    def changed(self, page, before):
        """True if something visible changed within 500ms. Looks at once first: most clicks show at once."""
        for _ in range(CLICK_TRIES):
            if js(page, "snapshot()") != before:
                return True
            page.wait_for_timeout(CLICK_WAIT_MS)
        return js(page, "snapshot()") != before

    def out_of_time(self):
        """Returns true if the time limit for clicking through this view has run out.

        The first call that returns true also reports that some states were left
        unopened.
        """
        if time.monotonic() <= self.deadline:
            return False
        if not self.told:
            self.told = True
            self.report.add(
                self.place,
                "cut-short",
                f"the click pass stopped after {self.limits['seconds']}s; states were left unopened",
            )
        return True

    def try_control(self, page, control, known, path, shown):
        """Hovers and clicks one control and checks what it opened, then what is inside that, down to the depth limit.

        `path` is the controls clicked to get here and `shown` the controls showing before this click. At the top
        level the page comes back fresh; deeper down it is left as it is and the caller replays the path.
        """
        pos = None if self.out_of_time() else js(page, f"center({json.dumps(control)})")
        if not pos:
            return page
        if self.full and not path:
            page.mouse.move(*pos)
            page.wait_for_timeout(60)
            self.report.add_all(self.place, js(page, f"contrastIn({json.dumps(control)})"))
        changed, page = self.click_and_check(page, pos, control, known, path, shown)
        if path or not changed:
            return page  # nothing to undo at the top level when the click changed nothing a person could see
        return self.fresh(page)

    def click_and_check(self, page, pos, control, known, path, shown):
        """Clicks and checks what opened. Returns whether the click changed anything a person could see, and the page
        the work ended on (looking inside a state replays the path on a new page)."""
        before = js(page, "snapshot()")
        js(page, "rememberTexts()")
        self.click_watching_animations(page, pos, control)
        if not self.changed(page, before):
            if self.full:
                self.report.add(self.place, "dead-control", f"clicking {control} changed nothing")
            return False, page
        wait_until_still(page)
        here = (*path, control)
        sig = js(page, "signature()")
        if page.url.split("#")[-1] != self.start_url.split("#")[-1]:
            return True, page  # a move to another view, which has its own pass
        depth = len(here)
        seen_at = self.states.get(sig)
        if seen_at is None and len(self.states) < self.limits["states"]:
            found = self.found[sig] = self.check_opened(page, control, known, here)
        elif seen_at is not None and depth < seen_at:
            found = self.found[sig]  # reached by a shorter route: look inside it from here
        else:
            return True, page
        self.states[sig] = depth
        if depth < self.limits["depth"]:
            page = self.descend(page, here, known | found, shown)
        return True, page

    def click_watching_animations(self, page, pos, control):
        """Clicks, and reports [replayed-animation] if the click made animations start somewhere else."""
        page.emulate_media(reduced_motion="no-preference")  # the checks otherwise run with motion reduced
        try:
            before = page.url
            js(page, "markAnimations()")
            page.mouse.click(*pos)
            page.wait_for_timeout(ANIMATION_WAIT_MS)
            if page.url == before:
                self.report.add_all(self.place, js(page, f"replayedAnimationProblems({json.dumps(control)})"))
        finally:
            page.emulate_media(reduced_motion="reduce")

    def check_toggle(self, page, control):
        """[same-job-same-component]: activating an on/off control must flip its state."""
        pos = js(page, f"center({json.dumps(control)})")
        if not pos:
            return self.fresh(page)
        before = js(page, f"toggleState({json.dumps(control)})")
        page.mouse.click(*pos)
        page.wait_for_timeout(CLICK_WAIT_MS)
        after = js(page, f"toggleState({json.dumps(control)})")
        if not after or not before:
            return self.fresh(page)
        if after["state"] == before["state"]:
            self.report.add(
                self.place, "same-job-same-component", f"on/off control {control} did not flip when activated"
            )
        elif after["text"] == before["text"]:
            self.report.add(
                self.place,
                "same-job-same-component",
                f"on/off control {control} shows no state text that changes when it flips (ON/OFF, Connected, ...)",
            )
        return self.fresh(page)

    def check_typing(self, page, control):
        """[focus-kept] and [replayed-animation]: typing a character must leave the field focused, caret after it."""
        pos = js(page, f"center({json.dumps(control)})")
        if pos:
            page.mouse.click(*pos)
            page.emulate_media(reduced_motion="no-preference")
            try:
                js(page, "markAnimations()")
                page.keyboard.type("a")
                page.wait_for_timeout(ANIMATION_WAIT_MS)
                state = js(page, f"typingState({json.dumps(control)})")
                self.report.add_all(self.place, js(page, f"replayedAnimationProblems({json.dumps(control)})"))
            finally:
                page.emulate_media(reduced_motion="reduce")
            if state and not state["focused"]:
                self.report.add(self.place, "focus-kept", f"typing a character in {control} took the focus out of it")
            elif state and state["typed"] and not state["caretAtEnd"]:
                self.report.add(
                    self.place, "focus-kept", f"typing a character in {control} moved the caret away from the end"
                )
        return self.fresh(page)

    def descend(self, page, path, known, shown):
        """Clicks the controls that appeared with the state at `path`, one at a time. Returns the page it ended on."""
        now = set(js(page, "visibleControls()"))
        kids = [c for c in js(page, "clickable()") if c not in shown][: self.limits["children"]]
        for number, kid in enumerate(kids):
            if number:
                page, ok = self.replay(page, path)
                if not ok:
                    return page
            page = self.try_control(page, kid, known, path, now)
        return page

    def check_opened(self, page, control, known, path=()):
        """Checks the page after a click: where the panel opened, the e-stop, layout, words, axe, contrast, and Escape.

        Returns the problems it found, so states opened from this one do not repeat them.
        """
        name = json.dumps(control)
        opened = self.place.with_note("after " + " > ".join(path or (control,)))
        self.report.add_all(
            self.place, js(page, f"opensInView({name})") + js(page, f"popupNear({name}, {bool_js(self.phone)})")
        )
        if js(page, "estopCount()"):
            self.report.add_all(opened, [(k, m + f" (with {control} open)") for k, m in js(page, "estop()")])
        result = js(page, f"scan({bool_js(self.phone)}, false)")
        found = {tuple(p) for p in result["problems"]}
        self.report.add_all(opened, [p for p in result["problems"] if tuple(p) not in known])
        self.report.add_all(opened, js(page, f"wordProblems({json.dumps(self.run.word_rules)})"))
        violations = set()
        if len(path) <= self.limits["picture_depth"]:  # axe and the contrast pictures are the slow part
            axe = analyze(self.run, page, opened)
            violations = axe.violations
            self.report.add_all(opened, [x for x in sorted(violations) if x not in known])
            check_pixel_contrast(self.run, page, opened, axe.unjudged)
        if self.full and js(page, "popupsLeft()"):
            self.check_escape(page, control, opened)
        return found | violations

    def check_escape(self, page, control, opened):
        """[keyboard]: Escape must close an open menu or sheet."""
        page.keyboard.press("Escape")
        page.wait_for_timeout(200)
        left = js(page, "popupsLeft()")
        if left:
            self.report.add(opened, "keyboard", f"Escape did not close {', '.join(left)} (opened by {control})")

    def check_announcement(self, page, control):
        """[announce]: a state change must show up in the data-announce live region."""
        pos = js(page, f"center({json.dumps(control)})")
        if not pos:
            return page
        before = js(page, "announceState()")
        page.mouse.click(*pos)
        page.wait_for_timeout(300)
        after = js(page, "announceState()")
        if not after["regions"]:
            self.report.add(self.place, "announce", f"{control} changes state but the page has no data-announce region")
        elif not after["live"]:
            self.report.add(self.place, "announce", "a data-announce region is not aria-live, status, alert, or log")
        elif after["text"] == before["text"]:
            self.report.add(self.place, "announce", f"clicking {control} did not change the data-announce region")
        return self.fresh(page)

    def check_double_tap(self, page, control):
        """[double-tap]: two clicks 50ms apart must leave the same result as one."""
        pos = js(page, f"center({json.dumps(control)})")
        if not pos:
            return page
        page.mouse.click(*pos)
        page.wait_for_timeout(300)
        once = js(page, "outcome()")
        page = self.fresh(page)
        pos = js(page, f"center({json.dumps(control)})")
        if not pos:
            return page  # the first tap's result hides the control on a fresh page too: nothing to compare
        page.mouse.click(*pos)
        page.wait_for_timeout(DOUBLE_TAP_GAP_MS)
        page.mouse.click(*pos)
        page.wait_for_timeout(300)
        if js(page, "outcome()") != once:
            self.report.add(self.place, "double-tap", f"two quick clicks on {control} give a different result than one")
        return self.fresh(page)

    def click_card(self, page, x, y, control):
        """[whole-card]: clicking a card's corner must do what its one control does."""
        before = js(page, "snapshot()")
        page.mouse.click(x, y)
        if self.changed(page, before):
            return self.fresh(page)
        self.report.add(self.place, "whole-card", f"clicking the corner of the card for {control} changed nothing")
        return page

    def tab_through(self, page):
        """[focus], [focus-not-obscured] and [keyboard]: tab to every control and look at where focus lands."""
        count = min(js(page, "focusBaseline()"), TAB_LIMIT)
        page.mouse.click(1, 1)
        page.evaluate("document.activeElement && document.activeElement.blur()")
        walk = TabWalk(self.report, self.place)
        for _ in range(count + 3):
            page.keyboard.press("Tab")
            if js(page, "focusLeftPage()"):
                walk.start_again()
                continue
            focus = js(page, "focusNow()")
            if focus and not walk.step(focus):
                break
        for label in js(page, "focusMissed()"):
            self.report.add(self.place, "keyboard", "Tab never reached " + label)


class TabWalk:
    """Follows the focus from one Tab press to the next, and reports the problems it finds."""

    def __init__(self, report, place):
        self.report, self.place = report, place
        self.first = self.last = None
        self.stuck = 0
        self.reported = set()

    def start_again(self):
        """Clears the last control of the walk. When Tab leaves the page, a browser can come back in at any control."""
        self.last = None
        self.stuck = 0

    def step(self, focus):
        """Checks one focus position. Returns False when the walk should end."""
        if self.first is None:
            self.first = focus["label"]
        elif focus["label"] == self.first:
            return False  # wrapped round to the start
        self.check_look(focus)
        if not self.check_trap(focus):
            return False
        self.check_order(focus)
        self.last = focus
        return True

    def check_look(self, focus):
        label = focus["label"]
        if focus["same"] and label not in self.reported:
            self.reported.add(label)
            self.report.add(self.place, "focus", "no visible focus indicator: " + label)
        if focus["covered"] and label not in self.reported:
            self.reported.add(label)
            self.report.add(self.place, "focus-not-obscured", f"focused control is under {focus['by']}: " + label)

    def check_trap(self, focus):
        """Focus stuck on one control for three presses is a trap."""
        if self.last and focus["label"] == self.last["label"]:
            self.stuck += 1
            if self.stuck == TRAP_REPEATS:
                self.report.add(self.place, "keyboard", "focus trap at " + focus["label"])
                return False
        else:
            self.stuck = 0
        return True

    def check_order(self, focus):
        """Reading order runs down one column, then down the column to its right."""
        last = self.last
        if not last or last["label"] == focus["label"] or focus["top"] >= last["top"] - ORDER_TOLERANCE_PX:
            return
        if focus["spatial"] and last["spatial"]:
            return  # ordered by place on a drawing, with a reason given in the page
        next_column = focus["left"] >= last["right"] - 8 or focus["region"] != last["region"]
        if not next_column:
            self.report.add(self.place, "keyboard", f"tab order jumps up from {last['label']} to {focus['label']}")
