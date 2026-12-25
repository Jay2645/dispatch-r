"""Tests the [slow] check on small pages.

One page is slow, one is fast, and some stay blank until a script fills them in.

    python -m unittest discover tools/screen-check/tests

The slow page does a lot of arithmetic when it loads, scrolls, or gets a tap. The check runs the CPU at a quarter
of its normal speed. At that speed, the arithmetic takes longer than the budgets allow. The page does enough
arithmetic to be slow on a fast computer too.
"""

import unittest

from run_tool import needs, of_check, run_tool
from screencheck.speed import RENDER_BUDGET_MS, settling_time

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


def slow_lines(page):
    """The [slow] problem lines for the page."""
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


@needs("slow")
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


@needs("slow")
class SlowLoads(unittest.TestCase):
    """If another program is busy, one load can take too long."""

    def settled_after(self, *times):
        loads = iter(times)
        return settling_time(lambda: next(loads))

    def test_one_slow_load_of_three_passes(self):
        self.assertLessEqual(self.settled_after(1000, 100, 100), RENDER_BUDGET_MS)

    def test_two_slow_loads_of_three_are_reported(self):
        self.assertGreater(self.settled_after(1000, 100, 900), RENDER_BUDGET_MS)


@needs("slow")
class SlowPhone(unittest.TestCase):
    def test_a_slow_page_is_flagged_for_render_scroll_and_tap(self):
        text = "\n".join(slow_lines(PAGE.format(heavy="true")))
        self.assertIn("to settle", text)
        self.assertIn("frames over", text)
        self.assertIn("tapping the button", text)

    def test_a_fast_page_passes(self):
        self.assertEqual(slow_lines(PAGE.format(heavy="false")), [])

    def test_a_page_still_changing_after_its_first_text_appears_is_flagged(self):
        """This page shows its heading after 300ms and keeps adding text until 1200ms. A page has 300ms to settle."""
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body><script>
        const add = (tag) => document.body.append(Object.assign(document.createElement(tag), {textContent: 'S'}));
        setTimeout(() => add('h1'), 300);
        for (let ms = 350; ms <= 1200; ms += 50) setTimeout(() => add('p'), ms);
        </script></body></html>"""
        self.assertIn("to settle", "\n".join(slow_lines(page)))

    def test_a_page_that_is_slow_on_every_first_visit_is_flagged(self):
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body><script>
        const show = () => { document.body.innerHTML = '<main><h1>S</h1></main>'; };
        setTimeout(show, document.cookie ? 0 : 1000);
        document.cookie = 'seen=yes';
        </script></body></html>"""
        self.assertIn("to settle", "\n".join(slow_lines(page)))

    def test_a_page_blank_for_a_second_is_flagged(self):
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body><script>
        setTimeout(() => { document.body.innerHTML = '<main><h1>S</h1></main>'; }, 1000);
        </script></body></html>"""
        self.assertIn("to settle", "\n".join(slow_lines(page)))

    def test_a_loading_screen_shown_for_a_second_is_flagged(self):
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body>
        <main aria-busy="true"><h1>S</h1></main><script>
        setTimeout(() => { document.body.innerHTML = '<main><h1>S</h1></main>'; }, 1000);
        </script></body></html>"""
        self.assertIn("to settle", "\n".join(slow_lines(page)))

    def test_a_loading_mark_that_is_hidden_from_sight_does_not_count_as_loading(self):
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body>
        <main><h1>S</h1><div aria-busy="true" style="visibility: hidden"></div></main></body></html>"""
        self.assertNotIn("to settle", "\n".join(slow_lines(page)))

    def test_a_slow_emergency_stop_drawn_a_second_late_is_flagged(self):
        page = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>s</title></head><body><script>
        const busy = () => { const end = performance.now() + 400; while (performance.now() < end); };
        setTimeout(() => {
          document.body.innerHTML = '<main><h1>S</h1><button data-estop>Stop</button></main>';
          document.querySelector('button').onclick = busy;
        }, 1000);
        </script></body></html>"""
        self.assertIn("tapping the emergency stop", "\n".join(slow_lines(page)))


if __name__ == "__main__":
    unittest.main()
