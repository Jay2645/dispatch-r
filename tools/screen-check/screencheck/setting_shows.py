"""[setting-shows]: if a person picks another look or theme, the page must change right away.

The check picks one look or theme at a time. After each pick, the check reads the colors and fonts on the page. The
check then loads the page again and reads them a second time. If the second reading differs from the first, the check
reports a problem. If two looks or two themes have the same colors and fonts, the check also reports a problem.
"""

from dataclasses import replace

from .session import SETTLE_MS, load_again
from .steps import find_settings, open_menus, pick_option

# Lists the colors and fonts on the page. If two elements look the same, they share one line. A page can show a message,
# such as "Saved", for a few seconds. The list leaves out such messages.
STYLES = """() => {
  const messages = 'output, [role="status"], [role="alert"], [aria-live]';
  const elements = [...document.querySelectorAll('html, body, body *')].filter((element) => !element.closest(messages));
  const styles = elements.map((element) => {
    const { color, backgroundColor, backgroundImage, fontFamily } = getComputedStyle(element);
    return [color, backgroundColor, backgroundImage, fontFamily].join(' ');
  });
  return [...new Set(styles)].sort().join('\\n');
}"""


def read_styles(page, option):
    """Opens the settings, and returns the colors and fonts on the page.

    A button can change color under the mouse or when it has the keyboard focus. The function moves both away first.
    """
    open_menus(page, until=f'[data-setting="{option}"]')
    page.mouse.move(0, 0)
    page.evaluate("document.activeElement?.blur()")
    page.wait_for_timeout(SETTLE_MS)
    return page.evaluate(STYLES)


def styles_after_pick(run, target, ctx, place, option):
    """Picks one option, and returns the colors and fonts on the page.

    If the colors or fonts change when the page loads again, the function reports a problem and returns `None`. If the
    option is missing from the page, the function also returns `None`.
    """
    page = run.open(ctx, target, place)
    if not pick_option(page, option):
        return None

    styles = read_styles(page, option)
    load_again(page)
    styles_after_reload = read_styles(page, option)
    page.close()
    if styles_after_reload == styles:
        return styles

    message = f"The check picked {option}. When the page loaded again, the colors or fonts changed."
    run.report.add(place.on_view("#start"), "setting-shows", message)
    return None


def styles_of_options(run, target, place):
    """Returns the colors and fonts that the page has for each look and theme."""
    keys = (*run.args.person_look_keys, *run.args.theme_keys)
    with run.browsing(place.size, place.theme, place.look, once=True) as ctx:
        options = [option for option in find_settings(run, target, ctx, place) if option.partition("=")[0] in keys]
        styles = {option: styles_after_pick(run, target, ctx, place, option) for option in options}
    return {option: found for option, found in styles.items() if found}


def check_settings_show(run, target, _views, place):
    """Picks each look and theme that the page offers.

    The `auto` theme uses the colors that the device asks for. On a light device, `auto` looks the same as the light
    theme, and that is not a problem. Because of `auto`, the check tries every option on a light device and on a dark
    device. If two options look the same on both devices, the check reports a problem.
    """
    light = styles_of_options(run, target, replace(place, theme="light"))
    dark = styles_of_options(run, target, replace(place, theme="dark"))
    seen = {}
    for option in light:
        key = option.partition("=")[0]
        twin = seen.setdefault((key, light[option], dark.get(option)), option)
        if twin != option:
            message = f"The page has the same colors and fonts for {twin} and {option}."
            run.report.add(place.on_view("#start"), "setting-shows", message)
