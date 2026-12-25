"""Tests for [cut-short] and [tool-error], which appear when a run stops early because of a limit or a failure.

`DrawnAfterLoading` checks pages that stay blank until a script draws them.

python -m unittest discover tools/screen-check/tests
"""

import contextlib
import io
import sys
import tempfile
import unittest
from itertools import chain, repeat
from pathlib import Path
from unittest import mock

from playwright.sync_api import TimeoutError as PlaywrightTimeout
from run_tool import BROWSER, QUICK_RUN, check_of
from screencheck import cli, explore, session, sweep
from screencheck.checklist import CANNOT_RUN

PAGE = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1>'
    '<a href="#one">One</a> <a href="#two">Two</a>'
    '<button data-control="menu" aria-haspopup="menu" onclick="this.nextElementSibling.hidden = false">Menu</button>'
    '<div role="menu" hidden><button role="menuitem">Item</button></div></main></body></html>'
)


def lines_of(html, checks, *patches, width="412"):
    """Runs the tool on a page at one size, in this process with `patches` applied, and returns the lines it printed."""
    with tempfile.TemporaryDirectory() as folder, contextlib.ExitStack() as stack:
        page = Path(folder) / "t.html"
        page.write_text(html, encoding="utf-8")
        argv = ["check.py", str(page), *QUICK_RUN, "--widths", width, "--looks", "a"]
        stack.enter_context(mock.patch.object(sys, "argv", [*argv, "--checks", checks]))
        for patch in patches:
            stack.enter_context(patch)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            cli.main("t")
    return out.getvalue().splitlines()


def cut_lines(*patches, checks="cut-short"):
    """The cut-short lines a run on PAGE prints."""
    return [line for line in lines_of(PAGE, checks, *patches) if check_of(line) == "cut-short"]


class CutShort(unittest.TestCase):
    def test_a_click_pass_out_of_time_is_reported(self):
        no_time = {"seconds": 0}
        lines = cut_lines(
            mock.patch.dict(explore.QUICK_LIMITS, no_time),
            mock.patch.dict(explore.FULL_LIMITS, no_time),
            checks="cut-short,dead-control",  # the click pass runs only for the checks that need it
        )
        self.assertTrue(any("click pass stopped" in line for line in lines), lines)

    def test_views_past_the_limit_are_reported(self):
        lines = cut_lines(mock.patch.object(sweep, "MAX_VIEWS", 1))
        self.assertTrue(any("#one" in line and "#two" in line for line in lines), lines)

    def test_a_run_inside_the_limits_says_nothing(self):
        self.assertEqual(cut_lines(), [])


class SizesAToolDoesNotRunAt(unittest.TestCase):
    def test_equal_access_asked_for_at_a_size_it_does_not_run_at_says_so(self):
        lines = [line for line in lines_of(PAGE, "equal-access", width="320") if check_of(line) == "cut-short"]
        self.assertTrue([line for line in lines if "equal-access runs only at" in line], lines)


class ToolErrors(unittest.TestCase):
    def test_work_that_failed_is_reported_even_when_other_checks_were_asked_for(self):
        """A run asked only for [clipped] must not read clean when the page-side checks could not run at all."""
        broken = PAGE.replace("<main>", "<script>Object.assign = null</script><main>")
        lines = lines_of(broken, "clipped")
        self.assertTrue(any(check_of(line) == "tool-error" for line in lines), lines)

    def test_a_page_that_stays_blank_is_reported_once_with_its_console_error(self):
        blank = PAGE.replace("<main>", "<script>console.error('no program')</script><main hidden>")
        lines = lines_of(
            blank, "clipped,console", mock.patch.object(session, "BLANK_TIMEOUT_MS", 500), width="320,412,1280"
        )
        self.assertEqual([check_of(line) for line in lines], ["console", "tool-error", None], lines)

    def test_a_view_that_stays_blank_is_reported_by_name_and_the_other_views_are_checked(self):
        blank_view = PAGE.replace(
            "<main>",
            """<main><a href="#blank">Blank</a><a href="#zoo">Zoo</a>
            <button id="small" hidden style="width: 20px; height: 20px; padding: 0">A</button>
            <script>
            document.querySelector('main').hidden = location.hash === '#blank';
            document.getElementById('small').hidden = location.hash !== '#zoo';
            </script>""",
        )
        lines = lines_of(blank_view, "touch-target", mock.patch.object(session, "BLANK_TIMEOUT_MS", 500))
        found = [(check_of(line), "#blank" in line, "#zoo" in line) for line in lines]
        self.assertIn(("cut-short", True, False), found, lines)
        self.assertIn(("touch-target", False, True), found, lines)
        self.assertNotIn("tool-error", [check_of(line) for line in lines], lines)

    def test_a_view_that_loads_too_slowly_once_is_tried_again(self):
        slow = PlaywrightTimeout("Page.goto: Timeout 60000ms exceeded.")
        # The tool opens the page once to find its looks. Then it opens the page again to run the checks.
        loads = mock.Mock(wraps=session.go_to, side_effect=chain([mock.DEFAULT, slow], repeat(mock.DEFAULT)))
        lines = lines_of(DRAWN_LATE, "touch-target", mock.patch.object(session, "go_to", loads))
        self.assertEqual([check_of(line) for line in lines], ["touch-target", None], lines)


# This page starts out blank, and a script fills it in a second later. A page
# built with WebAssembly starts out blank too.
DRAWN_LATE = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><script>'
    "setTimeout(() => { document.body.innerHTML = '<main><h1>T</h1>"
    '<button style="width: 20px; height: 20px; padding: 0; outline: none">A</button></main>\' }, 1000)'
    "</script></body></html>"
)

LOADING_SCREEN = DRAWN_LATE.replace("<body>", '<body><main aria-busy="true"><h1>T</h1></main>')

# Each page starts with the words "Please wait" and a loading screen marked `aria-busy`. A second later, a script
# replaces them with a heading and a button.
UNUSUAL_LOADING_MARKS = {
    name: DRAWN_LATE.replace("<body>", f"<body>{mark}")
    for name, mark in {
        "an empty loading screen": '<main><h1>Please wait</h1><div aria-busy="true"></div></main>',
        "a loading screen with display: contents": '<main aria-busy="true" style="display: contents"><h1>Please wait</h1></main>',
        "a loading screen in a shadow root": (
            "<main><h1>Please wait</h1><div id='host'></div></main><script>document.getElementById('host')"
            ".attachShadow({mode: 'open'}).innerHTML = '<div aria-busy=\"true\"></div>';</script>"
        ),
    }.items()
}


def late_page(script):
    """Adds a script to DRAWN_LATE. The script runs just before the page appears.

    `start` is 1 the first time the browser loads the page, 2 the second time, and so on.
    """
    count = "const start = 1 + Number(sessionStorage.start || 0); sessionStorage.start = start;"
    return DRAWN_LATE.replace("setTimeout(() => {", f"setTimeout(() => {{ {count} {script}")


class DrawnAfterLoading(unittest.TestCase):
    def test_a_button_drawn_a_second_late_is_checked(self):
        for check in {"touch-target", "alfa"} - CANNOT_RUN[BROWSER]:
            with self.subTest(check):
                self.assertTrue([line for line in lines_of(DRAWN_LATE, check) if "button" in line.lower()])

    def test_a_button_drawn_after_a_loading_screen_is_checked(self):
        for check in {"touch-target", "alfa"} - CANNOT_RUN[BROWSER]:
            with self.subTest(check):
                self.assertTrue([line for line in lines_of(LOADING_SCREEN, check) if "button" in line.lower()])

    def test_a_button_drawn_after_an_unusual_loading_mark_is_checked(self):
        for name, page in UNUSUAL_LOADING_MARKS.items():
            for check in {"touch-target", "alfa"} - CANNOT_RUN[BROWSER]:
                with self.subTest(name, check=check):
                    lines = lines_of(page, check)
                    self.assertTrue([line for line in lines if "button" in line.lower()], lines)

    def test_a_loading_mark_that_is_hidden_from_sight_is_not_waited_for(self):
        hidden = LOADING_SCREEN.replace('aria-busy="true"', 'aria-busy="true" style="visibility: hidden"')
        hidden = hidden.replace("document.body.innerHTML = ", "document.body.innerHTML += ")
        for check in {"touch-target", "alfa"} - CANNOT_RUN[BROWSER]:
            with self.subTest(check):
                lines = lines_of(hidden, check, mock.patch.object(session, "BLANK_TIMEOUT_MS", 5000))
                self.assertTrue([line for line in lines if "button" in line.lower()], lines)
                self.assertNotIn("tool-error", [check_of(line) for line in lines], lines)

    def test_a_loading_screen_that_never_goes_away_is_reported(self):
        stuck = LOADING_SCREEN.replace("setTimeout", "void")
        lines = lines_of(stuck, "touch-target", mock.patch.object(session, "BLANK_TIMEOUT_MS", 500))
        self.assertIn("tool-error", [check_of(line) for line in lines], lines)

    def test_a_view_that_keeps_its_loading_screen_is_reported(self):
        stuck = LOADING_SCREEN.replace("<button", '<a href="#two">Two</a><button').replace(
            "setTimeout", "if (location.hash !== '#two') setTimeout"
        )
        lines = lines_of(stuck, "cut-short", mock.patch.object(session, "BLANK_TIMEOUT_MS", 2000))
        self.assertIn("the page kept showing its loading screen", "\n".join(lines))

    def test_a_look_lost_by_a_page_that_starts_late_is_reported(self):
        for start in (1, 2):
            with self.subTest(start=start):
                lost = late_page(f"if (start === {start}) localStorage.setItem('dr-look', 'b');")
                self.assertIn("look-persists", [check_of(line) for line in lines_of(lost, "look-persists")])

    def test_a_setting_lost_by_a_page_that_starts_late_is_reported(self):
        """The tool loads this page three times. The third time is the reload that checks whether the setting was kept."""
        lost = late_page("if (start === 3) localStorage.removeItem('dr-units');").replace(
            "<button",
            """<button data-setting="dr-units=cm" onclick="localStorage.setItem(\\'dr-units\\', \\'cm\\')\"""",
        )
        self.assertIn("settings-persist", [check_of(line) for line in lines_of(lost, "settings-persist")])

    def test_a_page_that_forbids_eval_is_checked(self):
        """Some servers forbid the browser to run a string as JavaScript."""
        policy = """<meta http-equiv="Content-Security-Policy" content="script-src 'self' 'unsafe-inline'">"""
        for check in {"touch-target", "alfa"} - CANNOT_RUN[BROWSER]:
            with self.subTest(check):
                lines = lines_of(DRAWN_LATE.replace("<title>", policy + "<title>"), check)
                self.assertTrue([line for line in lines if "button" in line.lower()], lines)
                self.assertNotIn("tool-error", [check_of(line) for line in lines], lines)


NESTED = (
    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1>'
    '<button data-control="menu" aria-haspopup="menu" onclick="m.hidden = false">Menu</button>'
    '<div id="m" role="menu" hidden>'
    '<button data-control="a" onclick="p.hidden = false">A</button><button data-control="b">B</button>'
    '<button data-control="c">C</button><div id="p" hidden><button data-control="x">X</button>'
    '<button data-control="y">Y</button></div></div></main></body></html>'
)


class NoPageLeftOpen(unittest.TestCase):
    def test_the_click_pass_closes_every_page_it_opened(self):
        """A page left open keeps running and reporting into the next views' results."""
        left_open = []
        explore_view = explore.Explorer.explore

        def counting(self, page, known):
            explore_view(self, page, known)
            left_open.append(len(self.ctx.pages))

        lines_of(NESTED, "dead-control", mock.patch.object(explore.Explorer, "explore", counting))
        self.assertTrue(left_open)
        self.assertEqual(set(left_open), {0})


if __name__ == "__main__":
    unittest.main()
