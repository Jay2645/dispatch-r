"""Fixture tests for the squeezed-text check (narrow) and the reading-settings sweep.

    python -m unittest discover tools/screen-check/tests

They start a browser, so they need the tool's requirements installed.
"""

import unittest

from run_tool import of_check, run_pages
from screencheck.reading import reading_combinations, without_defaults
from screencheck.report import parse_line

SIZES_FIELD = 1  # the second field: the widths where the problem was found
VIEW_FIELD = 4  # the fifth tab-separated field of a problem line: the view and what was done on it

# When a person picks a text size, the real interface saves it in localStorage. This test page loads the size from
# the same place. The paragraph on the page has 1.5em of padding on its left and right. Larger text makes the
# padding wider too. At the largest size, the text is squeezed into a narrow column.
READING_PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 1em sans-serif} p {margin: 0; padding: 0 1.5em}</style>
<script>document.documentElement.style.fontSize = (localStorage.getItem('%(key)s') || '100') * 0.18 + 'px'</script>
</head><body><main><h1>T</h1>%(buttons)s<p>alpha bravo charlie delta</p></main></body></html>"""


def reading_page(sizes=(100, 200, 300), key="dr-text"):
    """A page whose text grows with the size chosen by a control for each of the sizes, in that order."""
    buttons = "".join(f'<button data-control="b{s}" data-setting="{key}={s}">{s}</button>' for s in sizes)
    return READING_PAGE % {"key": key, "buttons": buttons}


# A short heading in a box that holds 8 to 9 characters, and the same heading in a box that holds fewer.
TWO_WORDS = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 18px sans-serif} h2 {margin: 0; font: inherit; width: %dpx}</style></head>
<body><main><h2>Welcome Pat</h2></main></body></html>"""

# The same strip of text inside a container that is not drawn at all.
INVISIBLE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 18px sans-serif} p {margin: 0; width: 60px} div {opacity: %s}</style></head>
<body><main><h1>T</h1><div><p>alpha bravo charlie delta</p></div></main></body></html>"""

# Text that is squeezed at every setting. The reading control on the page changes nothing.
ALWAYS_SQUEEZED = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 18px sans-serif} p {margin: 0; width: 60px}</style></head>
<body><main><h1>T</h1>%s<p>alpha bravo charlie delta</p></main></body></html>"""
# This column takes up a tenth of the window's width. On a desktop, two words
# fit on each line. At 200% zoom, only one word fits.
SQUEEZED_WHEN_ZOOMED = ALWAYS_SQUEEZED.replace("width: 60px", "width: 10vw") % ""
CONTROL = '<button data-control="a" data-setting="dr-text=100">Standard</button><button data-control="b" data-setting="dr-text=300">Largest</button>'

# Text that is squeezed on a desktop window only, at the largest size.
DESKTOP_ONLY = reading_page().replace("</style>", "@media (min-width: 1000px) {p {padding: 0 520px}}</style>")

# A button that opens a panel; the panel's text is squeezed only at the largest text size, and nothing else is.
OPENED_PANEL = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    '<button data-control="more" data-opens="#panel" aria-expanded="false" '
    "onclick=\"document.getElementById('panel').hidden = false\">More</button>"
    '<div id="panel" hidden><p>alpha bravo charlie delta</p></div>',
)

# A label in a fixed-width box, sized in rem: its text fits at the standard size and is cut with an ellipsis at the largest.
ELLIPSIS = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    '<span style="display: block; width: 160px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis">'
    "alpha bravo</span>",
)

# Openers A and B are side by side. The panel of A covers B. Only the panel of B holds text that is
# squeezed at the largest size.
TWO_OPENERS = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    '<button data-control="a" data-opens="#pa" aria-expanded="false" '
    "onclick=\"document.getElementById('pa').hidden = false\">A</button>"
    '<button data-control="b" data-opens="#pb" aria-expanded="false" '
    "onclick=\"document.getElementById('pb').hidden = false\">B</button>"
    '<div id="pa" hidden style="position: fixed; inset: 0; background: #fff">ok</div>'
    '<div id="pb" hidden><p>alpha bravo charlie delta</p></div>',
)

# The header that both views share is squeezed only at the largest size.
TWO_VIEWS = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>", '<a href="#v2">Next</a><p>alpha bravo charlie delta</p>'
)

# A view that scrolls sideways only at the largest size, and has an opener.
WIDE_AT_LARGEST = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    '<div style="width: 10em; height: 10px; background: #ccc"></div>'
    '<button data-control="a" data-opens="#pa" aria-expanded="false" '
    'onclick="document.getElementById(\'pa\').hidden = false">A</button><div id="pa" hidden>ok</div>',
)

# A button that opens a panel with squeezed text, but is an opener only at the largest size.
OPENER_AT_LARGEST = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    '<button id="m" data-control="m" onclick="document.getElementById(\'pm\').hidden = false">M</button>'
    '<div id="pm" hidden><p>alpha bravo charlie delta</p></div>'
    "<script>if (localStorage.getItem('dr-text') === '300') document.getElementById('m').setAttribute('aria-haspopup', 'true')</script>",
)

# More openers than the sweep clicks.
MANY_OPENERS = reading_page((100, 300)).replace(
    "<p>alpha bravo charlie delta</p>",
    "".join(f'<button data-control="o{n}" data-opens="#x" aria-expanded="false">{n}</button>' for n in range(8)),
)

# A flex item squeezed to nothing (overflow hidden, nowrap) hides its text.
SQUEEZED_FLEX = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 18px sans-serif} .row {display: flex; width: 200px} .fixed {flex: none; width: 200px}
.item {flex: 1 1 0; min-width: 0; overflow: hidden}</style></head>
<body><main><h1>T</h1><div class="row"><div class="fixed">x</div><div class="item"><span style="white-space: nowrap">Hidden words here</span></div></div></main></body></html>"""

# A page that scrolls sideways at the defaults, and more at a larger text size.
WIDE_AT_DEFAULTS = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>
<style>body {margin: 0; font: 1em sans-serif} div {width: 200em; height: 20px; background: #ccc}</style>
<script>document.documentElement.style.fontSize = (localStorage.getItem('dr-text') || '100') * 0.18 + 'px'</script>
</head><body><main><h1>T</h1><button data-control="a" data-setting="dr-text=100">Standard</button>
<button data-control="b" data-setting="dr-text=300">Largest</button><div></div></main></body></html>"""

OPTIONS = ["--widths", "320", "--themes", "light", "--looks", "a", "--jobs", "1"]


def run_checks(pages, checks, *extra):
    """The lines the tool prints for pages given as (file name, text), with only these checks on."""
    return run_pages(pages, *OPTIONS, "--checks", checks, *extra)


def fields_of(lines, check):
    """The problem lines of one check, as lists of fields."""
    return [parse_line(line) for line in of_check(lines, check)]


def narrow_views(html, *extra):
    """The view field of every narrow problem the normal sweep prints for a page."""
    return [f[VIEW_FIELD] for f in fields_of(run_checks([("t.html", html)], "narrow", *extra), "narrow")]


def reading_lines(html, *extra, checks="reading-settings"):
    """The reading-sweep problems for a page, as lists of fields."""
    return fields_of(run_checks([("t.html", html)], checks, *extra), "reading-settings")


def reading_views(html, *extra):
    """The view field of every reading-sweep problem about squeezed text."""
    return [f[VIEW_FIELD] for f in reading_lines(html, *extra) if f[-1].startswith("[narrow]")]


class Narrow(unittest.TestCase):
    def test_two_words_in_a_box_that_holds_eight_characters_are_not_reported(self):
        self.assertEqual(narrow_views(TWO_WORDS % 90), [])

    def test_the_same_two_words_in_a_box_that_holds_fewer_are_reported(self):
        self.assertTrue(narrow_views(TWO_WORDS % 60))

    def test_text_cut_off_by_a_squeezed_overflow_hidden_item_is_still_reported_as_clipped(self):
        lines = run_checks([("t.html", SQUEEZED_FLEX)], "clipped")
        self.assertTrue(of_check(lines, "clipped"), lines)

    def test_text_inside_a_container_that_is_not_drawn_is_not_reported(self):
        self.assertTrue(narrow_views(INVISIBLE % "1"))
        self.assertEqual(narrow_views(INVISIBLE % "0"), [])


class OtherPasses(unittest.TestCase):
    def test_text_squeezed_only_at_200_percent_zoom_is_reported_by_reflow(self):
        found = fields_of(run_checks([("t.html", SQUEEZED_WHEN_ZOOMED)], "reflow"), "reflow")
        self.assertTrue([f for f in found if f[-1].startswith("[narrow]")], found)


class Combinations(unittest.TestCase):
    OFFERED = ("dr-text=100", "dr-font=standard", "dr-text=150", "dr-font=dyslexic", "dr-spacing=wide", "dr-other=x")

    def test_every_combination_of_the_values_of_two_keys(self):
        found = reading_combinations(self.OFFERED, ["dr-text", "dr-font"], quick=False)
        self.assertEqual(
            found,
            [
                {"dr-text": "100", "dr-font": "standard"},
                {"dr-text": "100", "dr-font": "dyslexic"},
                {"dr-text": "150", "dr-font": "standard"},
                {"dr-text": "150", "dr-font": "dyslexic"},
            ],
        )

    def test_a_key_the_page_does_not_offer_is_left_out(self):
        found = reading_combinations(self.OFFERED, ["dr-text", "dr-missing", "dr-spacing"], quick=False)
        self.assertEqual(
            found,
            [{"dr-text": "100", "dr-spacing": "wide"}, {"dr-text": "150", "dr-spacing": "wide"}],
        )

    def test_quick_takes_the_first_and_last_value_of_each_key(self):
        offered = ["dr-text=100", "dr-text=115", "dr-text=130", "dr-text=150", "dr-font=standard"]
        found = reading_combinations(offered, ["dr-text", "dr-font"], quick=True)
        self.assertEqual(
            found,
            [{"dr-text": "100", "dr-font": "standard"}, {"dr-text": "150", "dr-font": "standard"}],
        )

    def test_a_page_offering_no_reading_key_has_no_combination(self):
        self.assertEqual(reading_combinations(["dr-other=x"], ["dr-text"], quick=False), [])


class Defaults(unittest.TestCase):
    def test_the_combination_the_page_starts_in_is_not_tried_again(self):
        combinations = [{"dr-text": "100", "dr-font": "a"}, {"dr-text": "150", "dr-font": "a"}]
        self.assertEqual(without_defaults(combinations, {"dr-text": "100", "dr-font": "a"}), combinations[1:])

    def test_a_page_that_stores_no_default_leaves_every_combination(self):
        combinations = [{"dr-text": "100"}, {"dr-text": "150"}]
        self.assertEqual(without_defaults(combinations, {"dr-text": None}), combinations)


class ReadingSettings(unittest.TestCase):
    def test_a_narrow_column_at_the_largest_text_is_reported_with_its_combination(self):
        views = reading_views(reading_page())
        self.assertTrue(views)
        self.assertEqual({view.split()[-1] for view in views}, {"settings:dr-text=300"})

    def test_the_same_page_at_the_standard_settings_is_clean(self):
        self.assertEqual(narrow_views(reading_page()), [])

    def test_quick_uses_only_the_first_and_last_value_of_a_key(self):
        self.assertEqual(reading_views(reading_page((100, 300, 200)), "--quick"), [])
        quick = reading_views(reading_page(), "--quick")
        self.assertEqual({view.split()[-1] for view in quick}, {"settings:dr-text=300"})

    def test_identical_problems_in_several_combinations_are_one_line_naming_the_first(self):
        fields = [f for f in reading_lines(reading_page((100, 300, 400))) if f[-1].startswith("[narrow]")]
        self.assertEqual({f[VIEW_FIELD] for f in fields}, {"#start settings:dr-text=300"})
        self.assertTrue(all(f[-1].endswith("and 1 more places") for f in fields), fields)

    def test_a_problem_the_page_already_has_at_the_defaults_is_not_reported_again(self):
        lines = run_checks([("t.html", ALWAYS_SQUEEZED % CONTROL)], "narrow,reading-settings")
        self.assertEqual([f[VIEW_FIELD] for f in fields_of(lines, "narrow")], ["#start"])
        self.assertEqual(fields_of(lines, "reading-settings"), [])

    def test_a_page_that_already_scrolls_sideways_reports_no_more_when_it_scrolls_further(self):
        lines = run_checks([("t.html", WIDE_AT_DEFAULTS)], "sideways,reading-settings")
        self.assertTrue(of_check(lines, "sideways"))
        self.assertEqual(fields_of(lines, "reading-settings"), [])

    def test_a_panel_opened_by_a_control_is_checked_at_the_largest_settings(self):
        lines = run_checks([("t.html", OPENED_PANEL)], "narrow,reading-settings")
        self.assertEqual(fields_of(lines, "narrow"), [])
        views = [f[VIEW_FIELD] for f in fields_of(lines, "reading-settings") if f[-1].startswith("[narrow]")]
        self.assertEqual(views, ["#start after more settings:dr-text=300"])

    def test_text_newly_cut_off_with_an_ellipsis_is_reported(self):
        lines = run_checks([("t.html", ELLIPSIS)], "truncate,reading-settings")
        self.assertEqual(fields_of(lines, "truncate"), [])
        found = [f for f in fields_of(lines, "reading-settings") if f[-1].startswith("[truncate]")]
        self.assertEqual({f[VIEW_FIELD] for f in found}, {"#start settings:dr-text=300"})

    def test_each_opener_is_clicked_on_a_fresh_page(self):
        lines = run_checks([("t.html", TWO_OPENERS)], "narrow,reading-settings")
        views = [f[VIEW_FIELD] for f in fields_of(lines, "reading-settings") if f[-1].startswith("[narrow]")]
        self.assertEqual(views, ["#start after b settings:dr-text=300"])

    def test_a_squeeze_that_only_a_desktop_window_has_is_reported_at_that_width(self):
        found = reading_lines(DESKTOP_ONLY)
        self.assertTrue(any("1280" in f[SIZES_FIELD] for f in found), found)

    def test_a_problem_is_reported_under_its_own_name_with_the_check_in_the_message(self):
        found = reading_lines(reading_page())
        self.assertTrue(found and all(f[-1].startswith("[") for f in found), found)

    def test_skipping_the_check_leaves_out_the_sweep(self):
        lines = run_checks(
            [("t.html", ALWAYS_SQUEEZED % CONTROL)], "narrow,reading-settings", "--skip", "reading-settings"
        )
        self.assertTrue(of_check(lines, "narrow"))
        self.assertFalse([line for line in lines if "settings:" in line], lines)

    def test_each_key_with_no_value_found_is_reported_as_left_unchecked(self):
        pages = [("with.html", reading_page()), ("without.html", ALWAYS_SQUEEZED % "")]
        lines = run_checks(pages, "reading-settings")
        found = {f[0]: f[-1] for f in fields_of(lines, "cut-short")}
        self.assertEqual(set(found), {"with.html", "without.html"})
        self.assertIn("no reading settings found for dr-font, dr-spacing:", found["with.html"])
        self.assertIn("no reading settings found for dr-text, dr-font, dr-spacing:", found["without.html"])
        self.assertNotEqual(lines[-1], "0 problems")

    def test_two_views_that_share_a_squeezed_header_give_one_line(self):
        found = [f for f in reading_lines(TWO_VIEWS) if f[-1].startswith("[narrow]")]
        self.assertEqual(len(found), 1, found)
        self.assertTrue(found[0][-1].endswith("and 1 more places"), found)

    def test_an_opened_state_does_not_repeat_what_its_view_has(self):
        found = [f for f in reading_lines(WIDE_AT_LARGEST) if f[-1].startswith("[sideways]")]
        self.assertTrue(found)
        self.assertEqual({f[VIEW_FIELD] for f in found}, {"#start settings:dr-text=300"})

    def test_a_control_that_opens_something_only_at_the_largest_size_is_still_compared(self):
        views = [f[VIEW_FIELD] for f in reading_lines(OPENER_AT_LARGEST) if f[-1].startswith("[narrow]")]
        self.assertEqual(views, ["#start after m settings:dr-text=300"])

    def test_a_view_with_more_openers_than_the_sweep_clicks_is_reported_as_left_unchecked(self):
        found = [f for f in fields_of(run_checks([("t.html", MANY_OPENERS)], "reading-settings"), "cut-short")]
        self.assertTrue(any("openers" in f[-1] for f in found), found)

    def test_the_reading_keys_are_an_option(self):
        page = reading_page(key="my-size")
        self.assertEqual(reading_views(page), [])
        views = reading_views(page, "--reading-keys", "my-size")
        self.assertEqual({view.split()[-1] for view in views}, {"settings:my-size=300"})


if __name__ == "__main__":
    unittest.main()
