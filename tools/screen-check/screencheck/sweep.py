"""One pass over every view of a page at one size, theme, and look."""

import json
import urllib.parse

from .aria import baseline_or_compare_aria
from .axe import analyze
from .checklist import DEEP_CHECKS, SCAN_CHECKS
from .equalaccess import check_equal_access
from .explore import Explorer, wait_until_still
from .help_text import help_problems
from .pixel import check_field_edges, check_pixel_contrast
from .session import BlankPage, bool_js, js
from .sizes import is_phone
from .swipe import check_swipe_scroll
from .visual import baseline_or_compare, save_for_sheet

MAX_VIEWS = 80
SHEET_SIZES = {"320", "412", "768", "1280"}
VISUAL_SIZES = {"412", "1280"}


class Sweep:
    """Visits every view of a page (found by following its #links) and checks each one."""

    def __init__(self, run, target, place, full):
        self.run, self.target, self.place, self.full = run, target, place, full
        self.phone = is_phone(place.size)
        self.report = run.report

    def run_all(self, data):
        """Checks every view; fills `data` with each view's control ids. Returns the views that were checked."""
        todo, done, checked = [""], set(), set()
        with self.run.browsing(self.place.size, self.place.theme, self.place.look) as ctx:
            while todo and len(done) < MAX_VIEWS:
                view = todo.pop(0)
                if view in done:
                    continue
                done.add(view)
                links = self.check_view(ctx, view, data)
                if links is None:
                    continue
                checked.add(view)
                todo += [v for v in links if v not in done]
        left = sorted(set(todo) - done)
        if left:
            self.report.add(
                self.place.on_view("#all"), "cut-short", f"stopped at {MAX_VIEWS} views; not checked: {', '.join(left)}"
            )
        return checked

    def check_view(self, ctx, view, data):
        """Runs every check on one view. Returns the links found on it, or None if the view stayed blank."""
        place = self.place.on_view(view)
        try:
            page = self.run.open(ctx, self.target, place, perf=True)
        except BlankPage:
            self.report.add(place, "cut-short", "the view showed no text, so nothing on it was checked")
            return None
        found = self.scan_page(page, place)
        self.report.add_all(place, js(page, f"wordProblems({json.dumps(self.run.word_rules)})"))
        if place.theme == "light":  # the same words in every theme; reported once per page
            self.report.add_all(place.on_view("#all"), help_problems(js(page, "helpTexts()")))
        self.check_controls(page, place, data)
        self.check_estop(page, place)
        home = self.check_home(page, place)
        self.run.titles[page.title()].add((place.page, place.view or self.run.args.home_view))
        self.check_skip_link(page, place)
        self.check_order_and_nav(page, place)
        self.check_bars(page, place)
        if self.phone and place.theme == "light":  # where a swipe scrolls does not change with the colors
            check_swipe_scroll(self.run, page, place)
        self.save_images(page, place)
        links = js(page, "links()")
        if self.report.wants(*SCAN_CHECKS, *DEEP_CHECKS):
            Explorer(self, ctx, place).explore(page, found)
        page.close()
        if home:
            self.click_home(ctx, place, home)
        return links

    def scan_page(self, page, place):
        """The per-screen checks and axe. Returns the problems found (to tell new ones apart later)."""
        result = js(page, f"scan({bool_js(self.phone)})")
        self.report.add_all(place, result["problems"])
        self.report.add_all(place, js(page, "motion()"))
        axe = analyze(self.run, page, place)
        self.report.add_all(place, sorted(axe.violations))
        check_pixel_contrast(self.run, page, place, axe.unjudged)
        check_field_edges(self.run, page, place)
        check_equal_access(self.run, page, place)
        return {tuple(p) for p in result["problems"]} | axe.violations

    def check_controls(self, page, place, data):
        """[control-id] and what later checks compare: control ids, names, value, and component styles."""
        controls = js(page, "controls()")
        self.report.add_all(place, [("control-id", "control has no data-control: " + m) for m in controls["missing"]])
        data[(place.size, place.theme, place.view)][place.look] = {
            "ids": set(controls["ids"]),
            "estop": js(page, "estopCount()"),
        }
        for entity, name in js(page, "entities()"):
            self.run.entities[place.page][entity].add(name)
        for value, styles in js(page, "valueStyles()").items():
            self.run.values[(place.page, place.theme, place.look, value)].update(styles)
        jobs = js(page, "jobNav()")
        if jobs:
            self.run.job_navs[(place.theme, place.look, place.size)].setdefault(place.page, [tuple(j) for j in jobs])
        for component, style, label in js(page, "components()"):
            self.run.components[(place.theme, place.look, place.size, component)].append((place.page, style, label))

    def check_estop(self, page, place):
        """[estop]: visible, big enough, and uncovered. The stop is checked at the top and again at the bottom."""
        if not js(page, "estopCount()"):
            return
        self.report.add_all(place, js(page, "estop()"))
        js(page, "scrollToBottom()")
        page.wait_for_timeout(100)
        self.report.add_all(place, [(k, m + " (after scrolling to the bottom)") for k, m in js(page, "estop()")])
        js(page, "scrollToTop()")

    def check_home(self, page, place):
        """[home]: a Home control on screen. Returns where to click it, to try it later."""
        if place.view in ("", self.run.args.home_view) or js(page, "isDisplay()"):
            return None
        home = js(page, "home()")
        if not home:
            self.report.add(place, "home", "no Home control (data-home) is showing")
        elif not home["onScreen"]:
            self.report.add(place, "home", "the Home control is not on screen without scrolling, or is covered")
        else:
            return home
        return None

    def click_home(self, ctx, place, home):
        """[home]: clicking Home must reach the home view."""
        page = self.run.open(ctx, self.target, place)
        page.mouse.click(home["x"], home["y"])
        page.wait_for_timeout(300)
        fragment = urllib.parse.urlparse(page.url).fragment
        if fragment not in ("", self.run.args.home_view.lstrip("#")):
            self.report.add(place, "home", "clicking Home went to " + page.url.split("/")[-1] + ", not home")
        page.close()

    def check_skip_link(self, page, place):
        """[skip-link]: the page starts with a skip link, which comes into view when it has focus."""
        if not self.report.wants("skip-link"):
            return
        self.report.add_all(place, js(page, "skipLinkProblems()"))
        if not js(page, "focusSkipLink()"):
            return
        wait_until_still(page)
        self.report.add_all(place, js(page, "focusedSkipLinkProblems()"))

    def check_order_and_nav(self, page, place):
        """[nav-once] and [order] (the regions' order, on a phone)."""
        self.report.add_all(place, js(page, "navDuplicates()"))
        contract = self.run.contract[place.page]
        orders = contract.get("order", {})
        order = orders.get(place.view or "#start")
        if not (order and self.phone):
            return
        last = -1
        for region, top in js(page, f"regionTops({json.dumps(order)})"):
            if top is None:
                self.report.add(place, "order", f"region {region} is not showing")
            elif top < last - 1:
                self.report.add(
                    place,
                    "order",
                    f"region {region} is above the regions that should come before it (wanted: {', '.join(order)})",
                )
                return
            else:
                last = top

    def check_bars(self, page, place):
        """[fixed-covers]: nothing under a fixed or sticky bar at the top or the bottom of the scroll."""
        if not self.report.wants("fixed-covers"):
            return
        for where, wait, scroll in (("top", 60, "scrollToTop"), ("bottom", 150, "scrollToBottom")):
            js(page, scroll + "()")
            page.wait_for_timeout(wait)
            self.report.add_all(place, [(k, f"{m} (at the {where})") for k, m in js(page, f"coveredByBars({where!r})")])
        js(page, "scrollToTop()")

    def save_images(self, page, place):
        """Contact sheet screenshots, and baseline screenshots and accessibility trees, when asked for."""
        if self.run.args.sheet and place.size in SHEET_SIZES:
            save_for_sheet(self.run, page, place)
        if (self.run.args.baseline or self.run.args.compare) and place.size in VISUAL_SIZES:
            baseline_or_compare_aria(self.run, page, place)
            baseline_or_compare(self.run, page, place)
