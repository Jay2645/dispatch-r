"""Splits the screen check into items of work. One process can run them all, or several can share them.

An item is a tuple of (task, page index, payload). The payload depends on the task:

- "looks": None
- "sweep": (place, full)
- "steps": (look, views, size, step)
- "reading": (look, views, size)
- "speed": (look, views)

Each worker process has its own browser and page server. To keep the items apart, the process starts a fresh Run
for each one. The result of an item is a plain dictionary that the main process merges into its own Run.
"""

import atexit
import multiprocessing
import urllib.parse
from collections import defaultdict
from concurrent.futures import ProcessPoolExecutor

from playwright.sync_api import Error as PlaywrightError
from playwright.sync_api import sync_playwright

from . import (
    alfa,
    blank_start,
    colors,
    filters,
    long_language,
    phone_font,
    reading,
    setting_shows,
    states,
    steps,
    too_new,
    zoom,
)
from .contract import contract_path, load_contract
from .pages import read_pages
from .report import Place, Report
from .server import Server
from .session import Run, js
from .speed import check_speed
from .sweep import Sweep

RECYCLE_AFTER = 25  # items a browser handles before it is replaced by a fresh one
ATTEMPTS = 2  # an item is tried again once if the browser closes or times out under it
_worker = {}  # this process's browser, pages, and options, set up by start_worker


def start_worker(args):
    """Starts the page server and the browser once for each worker process."""
    playwright = sync_playwright().start()
    server = Server()
    pages = read_pages(args, server)
    _worker.update(
        args=args,
        pages=pages,
        browser=playwright[args.browser].launch(),
        stops=[playwright.stop],
        playwright=playwright,
        done=0,
    )
    atexit.register(stop_worker)


def stop_worker():
    """Stops the browser that this process started. If there is no browser, the function does nothing."""
    for stop in _worker.pop("stops", []):
        stop()


def ensure_browser():
    """Keeps this worker's browser healthy: a new one if it closed, or after many items (memory grows)."""
    browser = _worker["browser"]
    if browser.is_connected() and _worker["done"] < RECYCLE_AFTER:
        return
    if browser.is_connected():
        browser.close()
    _worker.update(browser=_worker["playwright"][_worker["args"].browser].launch(), done=0)


def new_run():
    """A Run with its own empty report, for one item."""
    args, pages = _worker["args"], _worker["pages"]
    report = Report(args.only, args.skip)
    run = Run(_worker["browser"], args, report)
    run.wrapped = pages.wrapped
    run.own_hosts = {urllib.parse.urlparse(target.url).netloc for target in pages.targets}
    for target in pages.targets:
        run.contract[target.name] = load_contract(contract_path(args, pages.files, target.name))
    return run


def find_looks(run, target):
    """Finds the names of the looks to check.

    Uses the names given with --looks. Without that option, the function reads the names from the page's data-looks
    attribute. If the page does not name any looks, the function uses "real" and "friendly". This function always opens
    the page to make sure that it loads.
    """
    with run.browsing("412", "light", "real") as ctx:
        page = run.open(ctx, target, Place(target.name, "412", "light", "real"))
        declared = js(page, "looksDeclared()")
    if run.args.looks:
        return [look for look in run.args.looks.split(",") if look]
    return declared or ["real", "friendly"]


def _on_look(check):
    """A step that is given only the look, not the whole place."""
    return lambda run, target, views, place: check(run, target, views, place.look)


# The steps made once per look, each with the checks it finds. Each step is a separate item, so they spread
# over the workers instead of running one after another.
LOOK_STEPS = (
    (("blank-start",), blank_start.check_blank_start),
    (("look-persists",), steps.check_look_persists),
    (("settings-persist",), steps.check_settings),
    (("setting-shows",), setting_shows.check_settings_show),
    (("reflow",), _on_look(zoom.check_reflow)),
    (("text-spacing",), _on_look(zoom.check_text_spacing)),
    (("forced-colors", "color-blind"), _on_look(colors.check_forced_and_colorblind)),
    (("phone-font",), _on_look(phone_font.check_phone_font)),
    (("long-language",), _on_look(long_language.check_long_language)),
    (("alfa",), alfa.check_alfa),
    (("too-new",), too_new.check_too_new),
    (("states",), states.check_states),
    (("dead-filter-option",), filters.check_filters),
    (("units",), steps.check_units),
    (("module-off",), steps.check_modules),
)


def do_looks(run, target, _payload):
    return {"looks": find_looks(run, target)}


def do_sweep(run, target, place_and_full):
    """Checks every view of the page at one size, theme, and look."""
    place, full = place_and_full
    data = defaultdict(dict)
    views = Sweep(run, target, place, full).run_all(data)
    return {"views": views, "data": dict(data)}


def do_steps(run, target, look_views_size_step):
    """One of the once-per-look steps: number `step` of LOOK_STEPS."""
    look, views, size, step = look_views_size_step
    LOOK_STEPS[step][1](run, target, views, Place(target.name, size, "light", look))
    return {}


def do_reading(run, target, look_views_size):
    """The reading-settings sweep for one look at one width."""
    look, views, size = look_views_size
    reading.check_reading(run, target, views, Place(target.name, size, "light", look))
    return {}


def do_speed(run, target, look_and_views):
    """[slow] for one look: render time, long tasks while scrolling, and tap speed."""
    look, views = look_and_views
    check_speed(run, target, views, look)
    return {}


HANDLERS = {"looks": do_looks, "sweep": do_sweep, "steps": do_steps, "reading": do_reading, "speed": do_speed}


FALLBACK = {
    "looks": {"looks": []},
    "sweep": {"views": set(), "data": {}},
    "steps": {},
    "reading": {},
    "speed": {},
}


def do_item(item):
    """Runs one item in this process; returns its result, with what the Run gathered.

    If the browser closes or times out, the item is tried again with a fresh browser; if it fails
    again the failure is reported as a problem and the rest of the work goes on.
    """
    task, index, payload = item
    target = _worker["pages"].targets[index]
    for attempt in range(ATTEMPTS):
        ensure_browser()
        run = new_run()
        try:
            result = HANDLERS[task](run, target, payload)
            break
        except PlaywrightError as error:
            note = str(error).splitlines()[0][:140]
            result = dict(FALLBACK[task])
            _worker["done"] = RECYCLE_AFTER  # so the next try starts with a fresh browser
    else:
        run.report.add(
            Place(target.name, "all", "any", "any", "#all"),
            "tool-error",
            f"{task} work failed {ATTEMPTS} times: {note}",
        )
    _worker["done"] += 1
    result["state"] = run.export_state()
    return result


class WorkPool:
    """Shares the items among worker processes. The `--jobs` option sets the number of workers.

    Every worker process opens its own browser. With `--jobs 1`, the class starts no workers and does the work itself.
    """

    def __init__(self, args, jobs):
        self.executor = None
        if jobs > 1:
            self.executor = ProcessPoolExecutor(
                max_workers=jobs,
                mp_context=multiprocessing.get_context("spawn"),
                initializer=start_worker,
                initargs=(args,),
            )
            return
        start_worker(args)

    def map(self, items):
        """Results of the items, in the order given."""
        if self.executor:
            return list(self.executor.map(do_item, items))
        return [do_item(item) for item in items]

    def close(self):
        if self.executor:
            self.executor.shutdown()
        stop_worker()
