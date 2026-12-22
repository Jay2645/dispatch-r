"""Filters: every choice a filter offers must find something."""

import json

from .report import Place
from .session import SETTLE_MS, js


def option_is_dead(page, index, value):
    """True if choosing this option of a filter leaves the results empty. None if the page has no
    data-result-count and no data-results."""
    point = js(page, f"chooseFilterOption({index}, {json.dumps(value)})")
    if point:
        page.mouse.click(*point)
    page.wait_for_timeout(SETTLE_MS)
    return js(page, "resultsEmpty()")


def check_view_filters(run, ctx, target, place):
    """Tries each option of each filter on a view, each on a fresh page, and reports the dead ones."""
    page = run.open(ctx, target, place)
    filters = js(page, "filterOptions()")
    page.close()
    for item in filters:
        for value in item["options"]:
            page = run.open(ctx, target, place)
            if option_is_dead(page, item["index"], value):
                run.report.add(
                    place, "dead-filter-option", f"choosing {value!r} in filter {item['index'] + 1} shows nothing"
                )
            page.close()


def check_filters(run, target, views, place):
    """[dead-filter-option]: no filter choice may produce an empty result list."""
    with run.browsing(place.size, "light", place.look) as ctx:
        for view in sorted(views):
            check_view_filters(run, ctx, target, Place(target.name, place.size, "light", place.look, view))
