"""[cut-short] and [tool-error]: when a limit or a failure stops the work early, the report says so instead of reading as clean.

python -m unittest discover tools/screen-check/tests
"""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from run_tool import check_of
from screencheck import cli, explore, sweep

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
        argv = ["check.py", str(page), "--widths", width, "--themes", "light", "--looks", "a", "--jobs", "1"]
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
