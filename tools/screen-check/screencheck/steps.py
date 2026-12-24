"""Steps made once per page rather than on every screen: persistence, settings, units, modules."""

import json

from .session import SETTLE_MS, each_view, go_to, js, wait_for_text

ALL_SETTINGS = "[...document.querySelectorAll('[data-setting]')].map(e => e.getAttribute('data-setting'))"
SAVED = "(key) => localStorage.getItem(key)"
SETTINGS_MENUS = 6  # how many menus to open while looking for settings


def check_look_persists(run, target, views, place):
    """[look-persists]: set a look once, visit every view, reload: it must still be the same."""
    with run.browsing(place.size, place.theme, place.look, once=True) as ctx:
        page = ctx.new_page()
        go_to(page, target.url)
        page.wait_for_timeout(SETTLE_MS)
        for view in sorted(v for v in views if v):
            go_to(page, target.url + view)
            page.wait_for_timeout(80)
        page.reload()
        wait_for_text(page)
        page.wait_for_timeout(SETTLE_MS)
        stored = page.evaluate("(ks) => ks.map(k => [k, localStorage.getItem(k)])", run.args.person_look_keys)
    for key, value in stored:
        if value != place.look:
            message = f"after visiting every view and reloading, {key} is {value!r}, not {place.look!r}"
            run.report.add(place.on_view("#start"), "look-persists", message)


def open_menus(page, count=SETTINGS_MENUS, until=None):
    """Opens the menus on the page one by one, up to `count`. Some options show only while their menu is open.

    `until` is the selector of one option. The function stops when that option is showing.
    """
    for control in js(page, "openers()")[:count]:
        if until and page.locator(until).first.is_visible():
            return
        pos = js(page, f"center({json.dumps(control)})")
        if pos:
            page.mouse.click(*pos)
            page.wait_for_timeout(150)


def find_settings(run, target, ctx, place):
    """Every data-setting="key=value" on the page, including those in menus, in the order the page has them."""
    page = run.open(ctx, target, place)
    settings = page.evaluate(ALL_SETTINGS)
    for control in js(page, "openers()")[:SETTINGS_MENUS]:
        pos = js(page, f"center({json.dumps(control)})")
        if pos:
            page.mouse.click(*pos)
            page.wait_for_timeout(150)
            settings += page.evaluate(ALL_SETTINGS)
    page.close()
    return list(dict.fromkeys(settings))


def pick_another(page, key, spec):
    """Switches a setting to a different value. A page saves a setting when the value changes."""
    for other in page.query_selector_all(f'[data-setting^="{key}="]:not([data-setting="{spec}"])'):
        if other.is_visible():
            other.click()
            page.wait_for_timeout(200)
            return


def check_first_visit(run, target, ctx, place, keys):
    """[settings-persist]: a page saves nothing until a person changes a setting."""
    page = run.open(ctx, target, place)
    page.evaluate("localStorage.clear()")
    page.reload()
    wait_for_text(page)
    page.wait_for_timeout(SETTLE_MS)
    for key in keys:
        saved = page.evaluate(SAVED, key)
        if saved is not None:
            message = f"On the first visit, the page saved {key} as {saved!r} before a person changed that setting."
            run.report.add(place.on_view("#start"), "settings-persist", message)
    page.close()


def pick_option(page, spec):
    """Picks one option of a setting. If the page does not show the option, the function returns False."""
    key = spec.partition("=")[0]
    choice = f'[data-setting="{spec}"]'
    open_menus(page, until=choice)
    if js(page, f"isPicked({json.dumps(choice)})"):
        pick_another(page, key, spec)
        open_menus(page, until=choice)
    option = page.query_selector(choice)
    if not option or not option.is_visible():
        return False
    option.click()
    page.wait_for_timeout(200)
    return True


def check_setting(run, target, ctx, place, spec_and_other_view):
    """[settings-persist]: picks an option, opens another view, and then loads the page again.

    The option must still be saved, and the page must show the option as picked.
    """
    spec, other_view = spec_and_other_view
    key, _, value = spec.partition("=")
    page = run.open(ctx, target, place)
    if not pick_option(page, spec):
        return
    go_to(page, target.url + other_view)
    page.wait_for_timeout(100)
    after_view = page.evaluate(SAVED, key)
    page.reload()
    wait_for_text(page)
    page.wait_for_timeout(SETTLE_MS)
    after_reload = page.evaluate(SAVED, key)
    open_menus(page, until=f'[data-setting="{spec}"]')
    shown = js(page, f"pickedOptions({json.dumps(key)})")
    page.close()
    if after_view != value or after_reload != value:
        run.report.add(
            place.on_view("#start"),
            "settings-persist",
            f"{key} chosen as {value!r} is {after_view!r} after a view change and {after_reload!r} after a reload",
        )
        return
    if shown and spec not in shown:
        message = (
            f"The check picked {spec} and loaded the page again. The page then showed {shown[0]} as the picked option."
        )
        run.report.add(place.on_view("#start"), "settings-persist", message)


def check_settings(run, target, views, place):
    """Each data-setting control, when clicked, must survive a view change and a reload."""
    other_view = max(views, default="")
    # once: the look is set before the first load only, so a look the setting chose is not written over on reload
    with run.browsing(place.size, "light", place.look, once=True) as ctx:
        settings = find_settings(run, target, ctx, place)
        keys = sorted({spec.partition("=")[0] for spec in settings})
        check_first_visit(run, target, ctx, place, keys)
        for spec in settings:
            check_setting(run, target, ctx, place, (spec, other_view))


def check_units(run, target, views, place):
    """[units]: no metric values show with inches chosen, or inches with metric chosen."""
    for system in ("in", "cm"):
        with run.browsing(place.size, "light", place.look, {run.args.units_key: system}) as ctx:
            for page, here in each_view(run, ctx, target, place, views):
                found = js(page, f"units({json.dumps(system)})")
                run.report.add_all(here, [(check, f"[{system}] " + msg) for check, msg in found])


def modules_by_view(run, target, views, place):
    """Module name -> the views that show something of it."""
    found = {}
    with run.browsing(place.size, "light", place.look) as ctx:
        for page, here in each_view(run, ctx, target, place, views):
            for module in js(page, "modules()"):
                found.setdefault(module, []).append(here.view)
    return found


def check_module_off(run, target, module_and_views, place):
    """[module-off]: a module that is switched off shows nothing and leaves no empty space."""
    module, views = module_and_views
    off_setting = {run.args.modules_off_key: json.dumps([module])}
    with (
        run.browsing(place.size, "light", place.look, off_setting) as off,
        run.browsing(place.size, "light", place.look) as on,
    ):
        for view in views:
            here = place.on_view(view)
            page = run.open(on, target, here)
            blank_before = set(js(page, "emptyBoxes()"))
            page.close()
            page = run.open(off, target, here)
            run.report.add_all(here, js(page, f"moduleLeft({json.dumps(module)})"))
            for box in sorted(set(js(page, "emptyBoxes()")) - blank_before):
                run.report.add(here, "module-off", f"empty space left with {module} off: {box}")
            page.close()


def check_modules(run, target, views, place):
    """Switches each module off in turn and checks what is left."""
    for module_and_views in modules_by_view(run, target, views, place).items():
        check_module_off(run, target, module_and_views, place)
