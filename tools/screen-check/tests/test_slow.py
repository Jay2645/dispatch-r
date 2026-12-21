"""Fixture tests for the [slow] check: a deliberately slow page, and a fast one.

    python -m unittest discover tools/screen-check/tests

The slow page does a lot of arithmetic on load, on every scroll, and on every tap, which the
4 times slower CPU stretches past the budgets. The numbers are generous so the test does not
depend on how fast the machine is.
"""

import unittest

from run_tool import of_check, run_tool

PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title><style>
body {{ margin: 0; font: 18px sans-serif }} .tall {{ height: 3000px }} button {{ width: 160px; height: 48px }}
</style></head><body><main><h1>S</h1><button id="b">Tap</button><div class="tall"></div></main>
<script>
function work(n) {{ let x = 0; for (let i = 0; i < n; i++) x += Math.sqrt(i); return x; }}
const heavy = {heavy};
if (heavy) {{
  setTimeout(() => {{ work(6e7); document.body.append(document.createElement('hr')); }}, 0);
  addEventListener('scroll', () => work(6e7), {{passive: true}});
  document.getElementById('b').addEventListener('click', () => {{ work(6e7); document.getElementById('b').textContent = 'Done'; }});
}}
</script></body></html>"""


def slow_lines(heavy):
    """The [slow] problem lines for the page."""
    page = PAGE.format(heavy="true" if heavy else "false")
    lines = run_tool(page, "--widths", "412", "--themes", "light", "--looks", "a", "--checks", "slow", "--jobs", "1")
    return of_check(lines, "slow")


ESTOP_PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title><style>
body {{ margin: 0; font: 18px sans-serif }} button {{ width: 160px; height: 48px }}
</style></head><body><main><h1>S</h1><button id="a">Tap</button><button id="stop" data-estop>Stop</button></main>
<script>
function spin(ms) {{ const t = performance.now(); while (performance.now() - t < ms) {{}} }}
document.getElementById('stop').addEventListener('click', () => {{ spin({stop_ms}); document.getElementById('stop').textContent = 'Stopped'; }});
document.getElementById('a').addEventListener('click', () => {{ document.getElementById('a').textContent = 'Done'; }});
</script></body></html>"""


class EmergencyStopBudget(unittest.TestCase):
    OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--checks", "slow", "--jobs", "1")

    def test_a_stop_handler_that_takes_about_80ms_throttled_gives_exactly_one_slow_line(self):
        lines = run_tool(ESTOP_PAGE.format(stop_ms=70), *self.OPTIONS)
        slow = of_check(lines, "slow")
        self.assertEqual(len(slow), 1)
        self.assertIn("emergency stop", slow[0])

    def test_a_quick_stop_handler_passes(self):
        lines = run_tool(ESTOP_PAGE.format(stop_ms=0), *self.OPTIONS)
        self.assertEqual(of_check(lines, "slow"), [])


class SlowPhone(unittest.TestCase):
    def test_a_slow_page_is_flagged_for_render_scroll_and_tap(self):
        text = "\n".join(slow_lines(heavy=True))
        self.assertIn("to settle", text)
        self.assertIn("frames over", text)
        self.assertIn("tap on a button", text)

    def test_a_fast_page_passes(self):
        self.assertEqual(slow_lines(heavy=False), [])


if __name__ == "__main__":
    unittest.main()
