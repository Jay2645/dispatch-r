"""[blank-start]: a page must show some text while its program loads.

A slow phone can take several seconds to download the program. A person who sees an empty page may think that Dispatch-R is
broken. This check holds back the WebAssembly (https://webassembly.org/) file, and looks at what the page shows without
the file.
"""

import re

from .pixel import HIDE_LETTERS
from .report import Place
from .session import SETTLE_MS

PROGRAM_FILE = re.compile(r"\.wasm(\?|$)")
# The check takes a picture of the page, hides the text, and takes a second picture. Any difference between the pictures
# counts as text. A moving progress bar would look like text to the check. This style hides progress bars.
HIDE_MOVING_PARTS = "progress {visibility: hidden !important}"
# Some SVG drawings move. The movement would look like text to the check. This script pauses every drawing.
PAUSE_DRAWINGS = "document.querySelectorAll('svg').forEach((drawing) => drawing.pauseAnimations())"
# Some pages paint a gradient inside the letters of a title. The gradient stays on the screen after the check hides the
# text. This script paints the gradient behind the whole title, and the letters disappear.
FILL_GRADIENTS = """() => {
  for (const element of document.querySelectorAll('*')) {
    if (getComputedStyle(element).backgroundClip.includes('text')) {
      element.style.setProperty('background-clip', 'border-box', 'important');
    }
  }
}"""


def picture(page):
    return page.screenshot(timeout=5000, animations="disabled")


def shows_text(page):
    """Returns true if a person can see text on the page.

    Takes one picture with the text and one with the text hidden. The pictures differ if the page shows text.
    """
    page.add_style_tag(content=HIDE_MOVING_PARTS)
    page.evaluate(PAUSE_DRAWINGS)
    before = picture(page)
    page.add_style_tag(content=HIDE_LETTERS)
    page.evaluate(FILL_GRADIENTS)
    return picture(page) != before


def check_blank_start(run, target, _views, place):
    """Opens the page in each theme, and holds back the program. Reports a problem if the page shows no text."""
    for theme in ("light", "dark"):
        with run.browsing(place.size, theme, place.look) as ctx:
            page = ctx.new_page()
            held = []
            page.route(PROGRAM_FILE, held.append)
            page.goto(target.url, wait_until="domcontentloaded")
            page.wait_for_timeout(SETTLE_MS)
            if not shows_text(page):
                here = Place(target.name, place.size, theme, place.look, "#start")
                run.report.add(here, "blank-start", "the page shows no text while its program loads")

            for route in held:
                route.abort()  # Playwright (https://playwright.dev/) prints an error if a request is never answered
