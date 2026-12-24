"""Declared states of a view (empty, loading, error, offline, ...), each shown by setting dr-state."""

from .checklist import LAYOUT_CHECKS
from .session import bool_js, js
from .sizes import is_phone


def declared_states(run, page_name):
    """Returns a dict that holds the names of the states for each view.

    The names come from the page's contract. If the contract lists no states, the dict is empty.
    """
    return (run.contract.get(page_name) or {}).get("states", {})


def view_text(page):
    """What a person could read on the page now."""
    return page.evaluate("document.body.innerText")


def check_state(run, target, place, name):
    """Shows one state of a view; returns its text, after checking the layout."""
    with run.browsing(place.size, place.theme, place.look, {run.args.state_key: name}) as ctx:
        here = place.with_note(f"state:{name}")
        page = run.open(ctx, target, here)
        found = js(page, f"scan({bool_js(is_phone(place.size))})")["problems"]
        run.report.add_all(here, [(k, m) for k, m in found if k in LAYOUT_CHECKS])
        text = view_text(page)
        page.close()
    return text


def check_view_states(run, target, at, names):
    """The declared states of one view: each must differ from the normal view and from the others."""
    with run.browsing(at.size, at.theme, at.look) as ctx:
        normal = run.open(ctx, target, at)
        seen = {view_text(normal): "the normal view"}
        normal.close()
    for name in names:
        text = check_state(run, target, at, name)
        if text in seen:
            run.report.add(at.with_note(f"state:{name}"), "states", f"state {name} looks the same as {seen[text]}")
        seen.setdefault(text, f"state {name}")


def check_states(run, target, views, place):
    """[states]: each declared state shows something of its own, with the layout intact."""
    for view, names in sorted(declared_states(run, target.name).items()):
        if view in views or view == "#start":
            check_view_states(run, target, place.on_view("" if view == "#start" else view), names)
