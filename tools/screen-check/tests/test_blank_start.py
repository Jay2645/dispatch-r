"""Tests the check that looks at a page while its program is still loading. Each test loads a small page."""

import unittest

from run_tool import BROWSER, of_check, run_pages

CHECK_NAME = "blank-start"
# The page writes its heading once the program has arrived. The tests use an empty file in place of a real program.
PAGE = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>%s</style></head>'
    '<body><main id="main">%s</main><script>fetch("program.wasm").then(() => {'
    'main.innerHTML = "<h1>Yard</h1>"})</script></body></html>'
)


def found_in(css, start):
    """Runs the check on a small page, and returns the lines it prints. `start` is what the page shows before its program arrives."""
    options = ("--browser", BROWSER, "--widths", "412", "--looks", "a", "--checks", CHECK_NAME, "--jobs", "1")
    lines = run_pages([("t.html", PAGE % (css, start))], *options, files=[("program.wasm", "")])
    return of_check(lines, CHECK_NAME)


class BlankStart(unittest.TestCase):
    def test_a_page_with_a_loading_message_passes(self):
        for start in ("<p>Loading</p>", '<svg><text y="30">Loading</text></svg>'):
            with self.subTest(start=start):
                self.assertEqual(found_in("", start), [])

    def test_a_loading_message_with_a_gradient_in_its_letters_passes(self):
        gradient = "linear-gradient(red, blue) text"
        for background in (gradient, f"{gradient} !important"):
            css = "p, button {font-size: 40px; color: transparent; background: " + background + "}"
            for start in ("<p>Loading</p>", "<button>Loading</button>"):
                with self.subTest(start=start, background=background):
                    self.assertEqual(found_in(css, start), [])

    def test_a_page_with_no_words_is_reported_in_light_and_in_dark(self):
        icon = '<svg width="40" height="40"><path d="M0 0h40v40H0z" fill="currentColor"/></svg>'
        turn = '<animateTransform attributeName="transform" type="rotate" to="360 20 20" dur="1s" repeatCount="indefinite"/>'
        spinner = f'<svg width="40" height="40"><path d="M0 0h20v20H0z">{turn}</path></svg>'
        box = '<div class="ring"></div>'
        css = (
            ".ring {width: 40px; height: 40px; border: 4px solid transparent; "
            "background: linear-gradient(white, white) padding-box, linear-gradient(red, blue) border-box}"
        )
        for start in ("", box, icon, spinner, "<progress></progress>", "<button></button>"):
            with self.subTest(start=start):
                found = found_in(css, start)
                self.assertEqual(len(found), 2, found)

    def test_a_message_that_cannot_be_seen_in_dark_is_reported(self):
        css = "body {color: black; background: white} @media (prefers-color-scheme: dark) {body {background: black}}"
        found = found_in(css, "<p>Loading</p>")
        self.assertEqual(len(found), 1, found)
        self.assertIn("\tdark\t", found[0])


if __name__ == "__main__":
    unittest.main()
