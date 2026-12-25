"""The reading settings: text size, font, and spacing a person picks, tried in every combination.

Text that reads well at the standard settings can squeeze, clip, or overlap when a person picks larger text, a
different font, or wider spacing (requirement UI-39). The settings are found from the page contract: controls
marked `data-setting="<storage key>=<value>"` whose key is one of --reading-keys. At each width, every view is
checked with nothing set and then with each combination. The report lists only the problems a combination
caused. A problem that several combinations cause gets one line. Reports that differ only in their numbers
count as the same problem.
"""

import itertools
import json

from .checklist import LAYOUT_CHECKS
from .explore import wait_until_still
from .phone_font import count_cause, more_places, root_cause
from .report import Place
from .session import bool_js, each_view, js
from .sizes import is_phone
from .steps import find_settings

READING_SIZES = ("320", "390", "1280")  # two phones and a desktop: a desktop squeezes text too
# On each view the sweep runs the layout checks and looks for other ways text is squeezed, cut off, or covered.
SWEEP_CHECKS = LAYOUT_CHECKS | {"truncate", "part-over-text", "decoration-over-text"}
OPENERS_CLICKED = 6  # openers clicked on each view; each costs a page load and a scan
STORED = "(keys) => Object.fromEntries(keys.map((key) => [key, localStorage.getItem(key)]))"


def offered_values(settings, keys):
    """key -> the values the page offers for it, in page order, for the reading keys it offers.

    `settings` are the page's "key=value" strings in page order.
    """
    offered = {key: [] for key in keys}
    for spec in settings:
        key, _, value = spec.partition("=")
        if key in offered:
            offered[key].append(value)
    return {key: values for key, values in offered.items() if values}


def reading_combinations(settings, keys, quick):
    """Returns a list of every combination of the reading settings on the page.

    Each combination is a dict with one value for each key that the page offers. If `quick` is true, the list uses only
    the first and last value of each key. If the page has no reading settings, the list is empty.
    """
    offered = offered_values(settings, keys)
    if quick:
        offered = {key: list(dict.fromkeys([values[0], values[-1]])) for key, values in offered.items()}
    if not offered:
        return []
    return [dict(zip(offered, combination, strict=True)) for combination in itertools.product(*offered.values())]


def largest_combination(settings, keys):
    """The combination of the last value of each key: the largest text, the widest spacing."""
    return {key: values[-1] for key, values in offered_values(settings, keys).items()}


def without_defaults(combinations, stored):
    """Returns the combinations that the check still has to try.

    The page already starts in one combination, so this function removes that one. `stored` maps each key to its value
    on a fresh load. If the page stores no value for a key, the value is None.
    """
    return [c for c in combinations if any(stored.get(key) != value for key, value in c.items())]


def note_for(combination):
    """Lists the reading settings that caused a problem. The report prints this list on the problem's line."""
    return "settings:" + ",".join(f"{key}={value}" for key, value in combination.items())


def sweep_problems(page, size):
    """The problems on the page now that the sweep looks for, as a set of (check, text)."""
    problems = js(page, f"scan({bool_js(is_phone(size))})")["problems"]
    return {(check, msg) for check, msg in problems if check in SWEEP_CHECKS}


def opened_state(run, ctx, target, here, opener):
    """The problems with one opener clicked on a freshly loaded view; None if there is nowhere to click."""
    page = run.open(ctx, target, here)
    try:
        position = js(page, f"center({json.dumps(opener)})")
        if not position:
            return None
        page.mouse.click(*position)
        wait_until_still(page)
        return sweep_problems(page, here.size)
    finally:
        page.close()


def opened_states(run, ctx, target, here, page):
    """{view after opener: problems} for the view's first openers (menus, pickers, controls that open something)."""
    openers = js(page, "openers()")
    if len(openers) > OPENERS_CLICKED:
        run.report.add(
            here,
            "cut-short",
            f"{len(openers)} openers on this view; the reading sweep clicks the first {OPENERS_CLICKED}",
        )
    states = {}
    for opener in openers[:OPENERS_CLICKED]:
        problems = opened_state(run, ctx, target, here, opener)
        if problems is not None:
            states[f"{here.view or '#start'} after {opener}"] = problems
    return states


def problems_by_view(run, target, views, place, settings, opened=False):
    """(view -> the sweep's problems as a set of (check, text), the values the reading keys hold on a fresh load).

    `settings` are stored before each page loads. opened: each view's opened states are included too.
    """
    found, stored = {}, None
    with run.browsing(place.size, "light", place.look, settings) as ctx:
        for page, here in each_view(run, ctx, target, place, views):
            if stored is None:
                stored = page.evaluate(STORED, run.args.reading_keys)
            found[here.view or "#start"] = sweep_problems(page, place.size)
            if opened:
                found |= opened_states(run, ctx, target, here, page)
    return found, stored or {}


def causes_of(problems):
    """The set of causes of some (check, text) problems."""
    return {root_cause(*problem) for problem in problems}


def new_in_states(defaults, changed):
    """Finds the problems that appear only after the settings change.

    The result is {state: [(check, text)]}. Each state is either a view or an
    opened state. An opened state is a view after a click on a control that
    opens something, such as a menu or a picker.

    An opened state is compared with the same state at the defaults. Some states open only under the changed
    settings. If a state does not open at the default settings, the function compares that state with the view that
    the click started from, at the default settings. Sometimes a view and its opened state have the same problem
    under the changed settings. The report then lists the problem once, for the view.
    """
    found = {}
    for state, problems in changed.items():
        view = state.partition(" after ")[0]
        known = causes_of(defaults.get(state, defaults[view]))
        if state != view:
            known |= causes_of(changed[view])
        found[state] = [p for p in sorted(problems) if root_cause(*p) not in known]
    return found


def new_under_settings(run, target, views, place, combinations, largest):
    """Finds the problems that appear only after the settings change.

    The function tries every combination of settings. The result is {cause:
    [first place, text, times seen]}.

    Each opened state costs a click and a scan. `largest` holds the last value of each key. To save time, the check
    looks at opened states only at the default settings and at `largest`. The largest settings squeeze an opened
    state the most.
    """
    defaults, stored = problems_by_view(run, target, views, place, None, opened=True)
    causes = {}
    for combination in without_defaults(combinations, stored):
        changed, _ = problems_by_view(run, target, views, place, combination, opened=combination == largest)
        for state, problems in new_in_states(defaults, changed).items():
            here = place.on_view(state).with_note(note_for(combination))
            for check, msg in problems:
                count_cause(causes, here, check, msg)
    return causes


def check_reading(run, target, views, place):
    """[reading-settings]: layout problems that appear at a width once the reading settings change."""
    with run.browsing(place.size, "light", place.look, once=True) as ctx:
        offered = find_settings(run, target, ctx, place)
    keys = run.args.reading_keys
    missing = [key for key in keys if key not in offered_values(offered, keys)]
    if missing:
        left_out = Place(target.name, "all", "any", "any", "#all")
        run.report.add(left_out, "cut-short", f"no reading settings found for {', '.join(missing)}: not tried")
    combinations = reading_combinations(offered, keys, run.args.quick)
    if not combinations:
        return
    largest = largest_combination(offered, keys)
    for here, text, count in new_under_settings(run, target, views, place, combinations, largest).values():
        run.report.add(here, "reading-settings", text + more_places(count))
