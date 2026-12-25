"""Tests the check that picks each look and theme. Each test loads a small page with a few options."""

import json
import unittest

from run_tool import BROWSER, of_check, run_pages

CHECK_NAME = "setting-shows"
SAVE = "localStorage.setItem(key, choice);"
SHOW = "show(key, choice);"
SCRIPT = """
const show = (key, choice) => document.documentElement.setAttribute(key, choice);
const pick = (key, choice) => { %s };
for (const key of %s) show(key, %s);
"""
LOOKS = ("dr-look=real", "dr-look=friendly")
CREAM_PAGE = "[dr-look=friendly] body {background: #fff8e0}"
RED_HEADING = "[dr-look=friendly] h1 {color: #700}"
NIGHT = "{background: #111; color: #eee}"


def page(css, options, on_pick=SAVE + SHOW, on_load="localStorage.getItem(key)", hidden=False, menu=""):
    """Returns the HTML of a small page. `menu` is the HTML of a button that opens the settings.

    A click on an option runs `on_pick`. When the page loads, the page shows the option from `on_load`. The `html`
    element has an attribute for each setting, such as `dr-look="friendly"`. The rules in `css` can use the attributes.
    """
    pairs = [option.split("=") for option in options]
    buttons = "".join(
        f"<button data-setting=\"{key}={choice}\" onclick=\"pick('{key}', '{choice}')\">{choice}</button>"
        for key, choice in pairs
    )
    settings = f"<div id='settings'{' hidden' if hidden or menu else ''}>{buttons}</div>"
    script = SCRIPT % (on_pick, json.dumps([key for key, _ in pairs]), on_load)
    return (
        f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>{css}</style></head>'
        f"<body><main><h1>Yard</h1>{menu}{settings}</main><script>{script}</script></body></html>"
    )


def found_in(*pages):
    """Runs the check on each page, and returns the lines it prints. The pages are called 0.html, 1.html, and so on."""
    options = ("--browser", BROWSER, "--widths", "412", "--looks", "real", "--checks", CHECK_NAME)
    return of_check(run_pages([(f"{n}.html", html) for n, html in enumerate(pages)], *options), CHECK_NAME)


class SettingShows(unittest.TestCase):
    def test_a_look_that_shows_right_away_passes(self):
        rules = (
            CREAM_PAGE,
            "[dr-look=friendly] {background: #fff8e0}",
            RED_HEADING,
            "[dr-look=friendly] h1 {font-family: monospace}",
            "[dr-look=friendly] h1 {background-image: linear-gradient(#fff, #eee)}",
            CREAM_PAGE + "button:hover, button:focus {background: #ffd}",
        )
        self.assertEqual(found_in(*(page(css, LOOKS) for css in rules)), [])

    def test_looks_and_themes_in_a_closed_menu_pass(self):
        css = f"{CREAM_PAGE} [dr-theme=dark] body {NIGHT} [aria-expanded=true] {{background: #ffd}}"
        menu = (
            '<button data-control="settings" aria-expanded="false" onclick="'
            "const panel = document.getElementById('settings'); panel.hidden = !panel.hidden;"
            "this.setAttribute('aria-expanded', !panel.hidden)\">Settings</button>"
        )
        options = (*LOOKS, "dr-theme=light", "dr-theme=dark")
        self.assertEqual(found_in(page(css, options, menu=menu)), [])

    def test_a_message_that_goes_away_passes(self):
        message = "document.querySelector('main').insertAdjacentHTML('beforeend', '<p role=status>Saved</p>');"
        css = CREAM_PAGE + "[role=status] {background: #060; color: #fff}"
        self.assertEqual(found_in(page(css, LOOKS, on_pick=SAVE + SHOW + message)), [])

    def test_a_look_that_shows_only_after_a_reload_is_reported(self):
        self.assert_changes_on_reload(on_pick=SAVE)

    def test_a_look_that_the_page_forgets_is_reported(self):
        self.assert_changes_on_reload(on_load="'real'")

    def assert_changes_on_reload(self, **script):
        """Runs the check on two small pages.

        The check tries each page in the light theme and again in the dark theme. Each time, the check must report the
        Friendly look.
        """
        found = found_in(page(CREAM_PAGE, LOOKS, **script), page(RED_HEADING, LOOKS, **script))
        fields = [line.split("\t") for line in found]
        pages_and_themes = [(name, theme) for name, _, theme, *_ in fields]
        self.assertEqual(
            pages_and_themes, [("0.html", "dark"), ("0.html", "light"), ("1.html", "dark"), ("1.html", "light")]
        )

        for line in found:
            self.assertIn("picked dr-look=friendly. When the page loaded again", line)

    def test_an_option_that_never_shows_is_reported(self):
        for key in ("dr-look", "dr-theme"):
            with self.subTest(key=key):
                options = (f"{key}=real", f"{key}=friendly", f"{key}=book")
                found = found_in(page(f"[{key}=book] body {{color: #700}}", options))
                self.assertEqual(len(found), 1, found)
                self.assertIn(f"the same colors and fonts for {key}=real and {key}=friendly", found[0])

    def test_an_auto_theme_that_follows_the_device_passes(self):
        css = f"[dr-theme=dark] body {NIGHT} @media (prefers-color-scheme: dark) {{ [dr-theme=auto] body {NIGHT} }}"
        themes = ("dr-theme=auto", "dr-theme=light", "dr-theme=dark")
        self.assertEqual(found_in(page(css, themes, on_load="localStorage.getItem(key) || 'auto'")), [])

    def test_options_that_nobody_can_click_are_left_out(self):
        self.assertEqual(found_in(page(CREAM_PAGE, LOOKS, hidden=True)), [])

    def test_a_default_look_for_the_layout_is_left_out(self):
        defaults = ("dr-shell-defaultlook=real", "dr-shell-defaultlook=friendly")
        self.assertEqual(found_in(page(CREAM_PAGE, defaults, on_pick=SAVE, on_load="'real'")), [])


if __name__ == "__main__":
    unittest.main()
