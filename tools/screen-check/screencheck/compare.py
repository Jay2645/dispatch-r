"""Checks that compare things across views and pages: names, value styles, component styles."""

from .contract import ANY
from .report import Place

PX_FIELDS = {"fontSize", "borderWidth", "borderRadius", "paddingTop", "paddingRight", "paddingBottom", "paddingLeft"}
PX_TOLERANCE = 2


def style_differences(a, b):
    """The fields in which two component styles differ (sizes within 2px count as equal)."""
    return [k for k in a if (abs(a[k] - b[k]) > PX_TOLERANCE if k in PX_FIELDS else a[k] != b[k])]


def common_style(items):
    """Finds the style that most items share and returns it as (page, style, count).

    Styles are the same when their sizes are within PX_TOLERANCE and everything else matches. Pages and views
    finish in a random order, so the first style seen may be the odd one out. When two styles are equally
    common, the one seen first is used. `count` is how many items share the style.
    """
    clusters = []  # [page, style, count]
    for page, style, _label in items:
        for cluster in clusters:
            if not style_differences(cluster[1], style):
                cluster[2] += 1
                break
        else:
            clusters.append([page, style, 1])
    best = max(clusters, key=lambda cluster: cluster[2])
    return best[0], best[1], best[2]


def check_components(run):
    """[component-style]: one type of component (same name, state, and surface) looks the same everywhere.

    The check needs at least two components of a type. If two or more share a style, the check reports the
    components that differ from the most common style. If no two match, it compares each one with the first.
    """
    for (theme, look, size, component), items in run.components.items():
        if len(items) < 2:  # noqa: PLR2004 - one instance has nothing to compare with
            continue
        reference_page, reference, count = common_style(items)
        how = "most others" if count > 1 else "the first seen"
        for page, style, label in items:
            different = style_differences(reference, style)
            if different:
                run.report.add(
                    Place(page, size, theme, look, "#all"),
                    "component-style",
                    f"{component} differs from {how} (as on {reference_page}) in {', '.join(different)}: {label}",
                )


def check_names_and_values(run, page):
    """[entity-name] and [value-style]: reports a thing with two names. It also reports a type of value drawn in two styles."""
    for entity, names in run.entities[page].items():
        if len(names) > 1:
            shown = " / ".join(f'"{n}"' for n in sorted(names))
            run.report.add(Place(page, "all", ANY, ANY, "#all"), "entity-name", f"{entity} is shown as {shown}")
    for (value_page, theme, look, value), styles in run.values.items():
        if value_page == page and len(styles) > 1:
            run.report.add(
                Place(page, "all", theme, look, "#all"),
                "value-style",
                f"{value} is drawn in {len(styles)} different styles",
            )


def check_job_navs(run):
    """[nav-consistency]: every page lists the same jobs in the same order. Each job is enabled or disabled alike."""
    for (theme, look, size), by_page in run.job_navs.items():
        first_page, first_jobs = next(iter(by_page.items()))
        for page, jobs in by_page.items():
            if jobs != first_jobs:
                run.report.add(
                    Place(page, size, theme, look, "#all"),
                    "nav-consistency",
                    job_difference(first_page, first_jobs, jobs),
                )


def check_titles(run):
    """[own-title]: no two views share a page title."""
    for title, views in run.titles.items():
        if len(views) > 1:
            names = ", ".join(f"{page} {view}" for page, view in sorted(views))
            place = Place(min(views)[0], "all", ANY, ANY, "#all")
            run.report.add(place, "own-title", f'{len(views)} views are titled "{title}": {names}')


def job_difference(first_page, first_jobs, jobs):
    """What differs between two job lists, in words."""
    states = {True: "disabled", False: "enabled"}
    now = {name: (state, icon) for name, state, icon in jobs}
    before = {name: (state, icon) for name, state, icon in first_jobs}
    changed = []
    for name, (state, icon) in now.items():
        if name in before and state != before[name][0]:
            changed.append(f"{name} is {states[state]} here but {states[before[name][0]]} on {first_page}")
        elif name in before and icon != before[name][1]:
            changed.append(f"{name} has another icon here than on {first_page}")
    if not changed:
        changed = [f"jobs {[n for n, _, _ in jobs]} differ from {first_page}'s {[n for n, _, _ in first_jobs]}"]
    return "; ".join(changed)
