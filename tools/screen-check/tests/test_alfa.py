"""Fixture tests for the [alfa] check (Siteimprove Alfa's ACT rules). Needs node and
`npm ci --prefix tools/screen-check/lint`.

python -m unittest discover tools/screen-check/tests
"""

import unittest
from types import SimpleNamespace

from run_tool import check_of, needs, run_tool
from screencheck.alfa import alfa_input
from screencheck.sourcelint import LINT

PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>body {margin: 16px; font: 16px sans-serif} button {display: block; margin: 12px; min-width: 48px; min-height: 48px} %s</style></head><body><main><h1>T</h1>%s</main></body></html>'
OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1")


def rules_at(size, css, body):
    """The Alfa rules that failed at one window size, with the element each names."""
    lines = run_tool(PAGE % (css, body), *OPTIONS, "--checks", "alfa")
    return {
        (check_of(line), line.split("\t")[6].split(" ")[0])
        for line in lines
        if check_of(line) and size in line.split("\t")[1].removesuffix("px").split(",")
    }


def rules(css, body):
    """The Alfa rules that failed on the page, with the element each names."""
    lines = run_tool(PAGE % (css, body), *OPTIONS, "--checks", "alfa")
    return {(check_of(line), line.split("\t")[6].split(" ")[0]) for line in lines if check_of(line)}


@unittest.skipUnless(
    (LINT / "node_modules" / "@siteimprove" / "alfa-rules").exists(),
    "run npm ci --prefix tools/screen-check/lint first",
)
@needs("alfa")
class Alfa(unittest.TestCase):
    def test_no_focus_style_a_small_target_and_locked_letter_spacing_each_fail_their_rule(self):
        css = ".bare:focus {outline: none} .small {display: inline-block; margin: 0; min-width: 0; min-height: 0; width: 20px; height: 20px; padding: 0}"
        body = (
            '<button class="bare" data-control="save">Save</button>'
            '<div><button class="small" data-control="x" aria-label="Close"></button>'
            '<button class="small" data-control="y" aria-label="Open"></button></div>'
            '<p style="letter-spacing: 0.05em !important">Locked spacing</p>'
        )
        found = rules(css, body)
        self.assertIn(("alfa:sia-r65", "button[data-control=save]"), found)
        self.assertIn(("alfa:sia-r111", "button[data-control=x]"), found)
        self.assertIn(("alfa:sia-r113", "button[data-control=x]"), found)
        self.assertIn(("alfa:sia-r91", "p"), found)

    def test_a_visible_focus_ring_a_large_target_and_free_spacing_pass(self):
        body = '<button data-control="save">Save</button><p style="letter-spacing: 0.2em">Free spacing</p>'
        self.assertEqual(rules("button:focus-visible {outline: 3px solid #000}", body), set())

    def test_a_large_target_partly_under_the_pinned_bottom_bar_is_not_called_small(self):
        css = (
            ".bar {position: fixed; inset-inline: 0; inset-block-end: 0; height: 60px; background: #ddd}"
            " .big {position: absolute; inset-block-start: 790px; width: 120px; height: 60px}"
        )
        body = '<button class="big" data-control="go">Go</button><nav class="bar"><a href="#a">Jobs</a></nav>'
        found = {rule for rule, element in rules_at("412", css, body) if element == "button[data-control=go]"}
        self.assertEqual(found & {"alfa:sia-r111", "alfa:sia-r113"}, set())

    def test_a_small_target_under_the_bar_is_still_small(self):
        css = (
            ".bar {position: fixed; inset-inline: 0; inset-block-end: 0; height: 60px; background: #ddd}"
            " .tiny {position: absolute; inset-block-start: 790px; min-width: 0; min-height: 0; width: 20px;"
            " height: 30px; padding: 0}"
        )
        body = '<button class="tiny" data-control="go" aria-label="Go"></button><nav class="bar"><a href="#a">Jobs</a></nav>'
        # At 412 the button sits under the bar; it must still be called small there.
        self.assertIn(("alfa:sia-r111", "button[data-control=go]"), rules_at("412", css, body))

    def test_a_view_alfa_fails_on_is_named_and_the_other_views_are_still_checked(self):
        broken = (
            "<script>if (location.hash === '#broken') Object.defineProperty(Document.prototype, 'styleSheets',"
            " {get() { throw new Error('style sheets unreadable'); }});</script>"
        )
        body = broken + '<a href="#broken">Broken</a><button class="bare" data-control="save">Save</button>'
        lines = run_tool(PAGE % (".bare:focus {outline: none}", body), *OPTIONS, "--checks", "alfa,tool-error")
        errors = [line for line in lines if check_of(line) == "tool-error"]
        self.assertTrue(errors and all("#broken" in line and "style sheets unreadable" in line for line in errors))
        self.assertTrue(any("#start" in line and check_of(line) == "alfa:sia-r65" for line in lines))


class SameBrowser(unittest.TestCase):
    def test_alfa_is_given_the_chromium_every_other_check_uses(self):
        """Alfa must use the same Chromium (https://www.chromium.org/) as the other checks.

        Playwright (https://playwright.dev/) has a package for Python (https://www.python.org/) and one for Node
        (https://nodejs.org/). If the packages have different versions, each one needs its own build of Chromium.
        """
        browser = SimpleNamespace(browser_type=SimpleNamespace(executable_path="/the/chromium"))
        run = SimpleNamespace(browser=browser, storage=lambda theme, look: {})
        payload = alfa_input(run, SimpleNamespace(url="http://x/"), {""}, "a")
        self.assertEqual(payload["chromium"], "/the/chromium")


if __name__ == "__main__":
    unittest.main()
