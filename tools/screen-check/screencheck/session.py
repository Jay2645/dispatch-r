"""The browser session: contexts, pages, and calls into the page-side checks."""

import json
import re
import urllib.parse
from collections import defaultdict
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path

from playwright.sync_api import Error as PlaywrightError
from playwright.sync_api import TimeoutError as PlaywrightTimeout
from playwright.sync_api import expect

from .output import complain
from .sizes import dims, is_phone
from .words import word_rules

HERE = Path(__file__).resolve().parent.parent
SETTLE_MS = 150
# A busy machine needs longer than the 30 seconds that Playwright (https://playwright.dev/) allows.
DEFAULT_TIMEOUT_MS = 60000
BLANK_TIMEOUT_MS = 15000  # how long a page may stay blank or keep its loading screen
MAX_LAYOUT_SHIFT = 0.1  # the "good" limit for cumulative layout shift
LOCAL_HOSTS = ("127.0.0.1", "localhost")

# The page-side checks are several object literals in js/, merged into one so
# they can call each other.
# Each file ends "});" (the formatter adds the semicolon), which has to go.
_SOURCES = ",".join(f.read_text(encoding="utf-8").strip().removesuffix(";") for f in sorted((HERE / "js").glob("*.js")))
CALL = "(Object.assign({}," + _SOURCES + "))"

# The web-vitals library (pinned in lint/package.json) measures layout shift and interactions, and
# js/init/perf.js stores the results. Both run before the scripts in the page, so nothing is missed.
VITALS_SCRIPT = HERE / "lint" / "node_modules" / "web-vitals" / "dist" / "web-vitals.attribution.iife.js"


def vitals_installed():
    """Checks that the web-vitals script is installed, and prints how to install it if it is missing."""
    if VITALS_SCRIPT.exists():
        return True
    complain("web-vitals is not installed: run `npm ci --prefix tools/screen-check/lint`")
    return False


def perf_script():
    """The init script that measures layout shift and interactions: web-vitals, then our use of it."""
    ours = (HERE / "js" / "init" / "perf.js").read_text(encoding="utf-8")
    return VITALS_SCRIPT.read_text(encoding="utf-8") + "\n" + ours


def js(page, expr):
    """Runs `expr` as a method call on the page-side checks, e.g. "scan(true)"."""
    return page.evaluate(CALL + "." + expr)


def js_with(page, method, argument):
    """Calls a page-side method with one argument (a number, a list, or a dict), e.g. ("meanLuma", base64 text)."""
    return page.evaluate("(argument) => " + CALL + "." + method + "(argument)", argument)


@contextmanager
def painted_background(page):
    """If a page has no background, this function gives it the browser's default background color.

    The page looks the same. axe and IBM Equal Access assume that a page with no background color is white. In dark
    mode that guess is wrong, and their contrast results are wrong too.
    """
    if not js(page, "hasDefaultBackground()"):
        yield
        return
    style = page.add_style_tag(content="html {background-color: Canvas !important}")
    try:
        yield
    finally:
        style.evaluate("e => e.remove()")


def bool_js(value):
    """Turns True or False from Python (https://www.python.org/) into JavaScript."""
    return "true" if value else "false"


class BlankPage(PlaywrightError):
    """The page did not show its text."""


def wait_for_text(page):
    """Waits until the loading screen is gone and the page shows some text. A script fills in some pages after they load."""
    try:
        page.wait_for_function(f"() => !{CALL}.loading()", timeout=BLANK_TIMEOUT_MS)
    except PlaywrightTimeout as error:
        raise BlankPage("the page kept showing its loading screen") from error

    any_text = re.compile(r"\S")
    try:
        expect(page.locator("body")).to_have_text(any_text, use_inner_text=True, timeout=BLANK_TIMEOUT_MS)
    except AssertionError as error:
        raise BlankPage("the page showed no text") from error


def go_to(page, address):
    """Opens an address and waits until the page is ready to check."""
    page.goto(address)
    wait_for_text(page)


def load_again(page):
    """Loads the page again and waits until the page is ready to check."""
    page.reload()
    wait_for_text(page)
    page.wait_for_timeout(SETTLE_MS)


@dataclass(frozen=True)
class Target:
    """The short name and address of a page to check."""

    name: str
    url: str


class Run:
    """The browser, the options, the report, and what is gathered across pages."""

    def __init__(self, browser, args, report):
        self.browser, self.args, self.report = browser, args, report
        self.wrapped = set()  # page names the tool had to wrap
        self.contract = {}  # page -> contract JSON
        self.entities = defaultdict(lambda: defaultdict(set))  # page -> entity -> names
        self.values = defaultdict(set)  # (page, theme, look, value) -> styles
        self.job_navs = defaultdict(dict)  # (theme, look, size) -> {page: jobs}
        self.titles = defaultdict(set)  # page title -> {(page, view)}
        self.components = defaultdict(list)  # (theme, look, size, component) -> [(page, style, label)]
        self.axe_source = None
        self.ace_source = None
        self.word_rules = word_rules()
        # The pages to check come from these servers, each written as host:port.
        # Without --simulated, context() blocks requests to any other server.
        self.own_hosts = set()

    def context(self, size, theme, look, extra=None, once=False):
        """A browser context at a size. storage_script sets the look and theme before the page loads."""
        width, height = dims(size)
        ctx = self.browser.new_context(
            viewport={"width": width, "height": height},
            color_scheme="light" if theme == "contrast" else theme,
            contrast="more" if theme == "contrast" else "no-preference",
            reduced_motion="reduce",
            has_touch=is_phone(size),
            service_workers="allow" if self.args.simulated else "block",  # a worker's requests would pass the guard
        )
        if not self.args.simulated:
            keep_to_own_server(ctx, self.own_hosts)
        ctx.add_init_script(self.storage_script(theme, look, extra, once))
        if self.report.wants("layout-shift", "slow"):  # web-vitals is only installed and needed for these
            ctx.add_init_script(perf_script())
        ctx.set_default_timeout(DEFAULT_TIMEOUT_MS)
        return ctx

    def storage_script(self, theme, look, extra, once):
        """Returns a script that sets the start settings of a page.

        The browser runs the script before any script in the page.

        Every view has to be checked in the same state. For this reason, each
        new page (tab) starts from these settings alone. An earlier page may
        have stored something, such as a setting that the click pass chose on
        another view. The script clears it when a new page opens. If the page
        stores a setting itself, the setting stays through a view change or a
        reload. If `once` is true, the script sets the start settings only on
        the first load of the page.
        """
        setting = (
            "for (const [k,v] of Object.entries("
            + json.dumps(self.storage(theme, look, extra))
            + ")) localStorage.setItem(k, v);"
        )
        first = "localStorage.clear(); " + (setting if once else "")
        script = "if (!sessionStorage.getItem('sc-init')) { sessionStorage.setItem('sc-init','1'); " + first + " }"
        return "try{" + script + ("" if once else setting) + "}catch(e){}"

    def storage(self, theme, look, extra=None):
        """The localStorage settings for the start of a page: the look, the contrast theme, and any `extra`."""
        settings = dict.fromkeys(self.args.look_keys, look)
        if theme == "contrast":
            settings.update(dict.fromkeys(self.args.theme_keys, "contrast"))
        settings.update(extra or {})
        return settings

    @contextmanager
    def browsing(self, size, theme, look, extra=None, once=False):
        """A browser context that is closed when the block ends."""
        ctx = self.context(size, theme, look, extra, once)
        try:
            yield ctx
        finally:
            ctx.close()

    def open(self, ctx, target, place, perf=False):
        """Opens one view on a fresh page and records console errors and requests to other hosts."""
        page = ctx.new_page()
        self._watch(page, target, place)
        go_to(page, target.url + place.view)
        page.wait_for_timeout(SETTLE_MS)
        if perf and self.report.wants("layout-shift"):
            self._report_performance(page, place)
        return page

    def export_state(self):
        """What this Run gathered, as plain data that can be sent to another process."""
        return {
            "rows": self.report.rows,
            "entities": {page: dict(entities) for page, entities in self.entities.items()},
            "values": dict(self.values),
            "components": dict(self.components),
            "job_navs": dict(self.job_navs),
            "titles": dict(self.titles),
        }

    def merge_state(self, state):
        """Adds what another Run gathered (see export_state) to this one."""
        for key, sizes in state["rows"].items():
            self.report.rows.setdefault(key, set()).update(sizes)
        for page, entities in state["entities"].items():
            for entity, names in entities.items():
                self.entities[page][entity] |= names
        for key, styles in state["values"].items():
            self.values[key] |= styles
        for key, items in state["components"].items():
            self.components[key].extend(items)
        for key, by_page in state["job_navs"].items():
            self.job_navs[key].update(by_page)
        for title, views in state["titles"].items():
            self.titles[title] |= views

    def fresh(self, page, ctx, target, place):
        """Closes a page and opens the same view again, in its starting state."""
        page.close()
        return self.open(ctx, target, place)

    def _watch(self, page, target, place):
        """Reports console errors, uncaught exceptions, and requests to other hosts."""
        seen = set()
        host = urllib.parse.urlparse(target.url).netloc

        def note(check, msg):
            if (check, msg) not in seen:
                seen.add((check, msg))
                self.report.add(place, check, msg)

        stopped = "" if self.args.simulated else " (stopped)"  # see keep_to_own_server

        def on_contact(connection, address):
            url = urllib.parse.urlparse(address)
            if url.netloc not in self.own_hosts | {host} and (stopped or url.hostname not in LOCAL_HOSTS):
                note("no-network", f"{connection} to another host{stopped}: {url.netloc}")

        def on_web_socket(socket):  # the context's guard would stop it silently; here it is also reported
            if urllib.parse.urlparse(socket.url).netloc in self.own_hosts | {host}:
                socket.connect_to_server()
                return
            on_contact("web socket", socket.url)
            socket.close()

        page.on("console", lambda m: m.type == "error" and note("console", "console error: " + m.text[:160]))
        page.on("pageerror", lambda e: note("console", "uncaught exception: " + str(e)[:160]))
        page.on("request", lambda r: r.url.startswith("http") and on_contact("request", r.url))
        if stopped:
            page.route_web_socket("**/*", on_web_socket)

    def _report_performance(self, page, place):
        perf = js(page, "perf()")
        if perf["cls"] >= MAX_LAYOUT_SHIFT:
            self.report.add(
                place, "layout-shift", f"layout shifted {perf['cls']:.2f} after load (limit {MAX_LAYOUT_SHIFT})"
            )


def keep_to_own_server(ctx, hosts):
    """Lets the pages and popups in a browser context reach only the servers in `hosts`.

    The tool presses every control on a page. If a button sent a command to Dispatch-R or JMRI
    (https://www.jmri.org/) on this machine, a real train could move. `Run.open` watches each page it opens and
    reports the blocked requests as [no-network]. The tool blocks requests from popups too, but it does not
    report them. Use --simulated to let the requests through when no real trains are connected.
    """

    def on_route(route):
        if urllib.parse.urlparse(route.request.url).netloc in hosts:
            route.fallback()  # on to any other route the tool set (the pseudo-localization files)
            return
        route.abort()

    def on_web_socket(socket):
        if urllib.parse.urlparse(socket.url).netloc in hosts:
            socket.connect_to_server()
            return
        socket.close()

    ctx.route("**/*", on_route)
    ctx.route_web_socket("**/*", on_web_socket)


def each_view(run, ctx, target, place, views):
    """Opens each view in turn, yielding (page, place); the page is closed when the loop moves on."""
    for view in sorted(views):
        here = place.on_view(view)
        page = run.open(ctx, target, here)
        try:
            yield page, here
        finally:
            page.close()
