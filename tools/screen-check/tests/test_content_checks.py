"""Fixture tests for the checks on wording and layout.

    python -m unittest discover tools/screen-check/tests

Each page breaks a rule, and a twin keeps it.
"""

import tempfile
import unittest
from pathlib import Path

from playwright.sync_api import sync_playwright
from run_tool import BROWSER, of_check, run_tool
from screencheck import long_language
from screencheck.server import Server
from screencheck.session import js
from test_phone_checks import HEAD, options_for, problems

PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body>%s</body></html>'


class Words(unittest.TestCase):
    def test_a_banned_phrase_is_flagged(self):
        self.assertTrue(problems("words", "", "<p>Write the box number on the lid</p>"))

    def test_the_approved_word_passes(self):
        self.assertEqual(problems("words", "", "<p>Write the label on the case</p>"), [])

    def test_a_box_before_a_code_is_flagged(self):
        self.assertTrue(problems("words", "", "<p>Pick list, box 0042</p>"))


class DuplicateAction(unittest.TestCase):
    def test_a_tab_and_a_link_to_the_same_view_are_flagged(self):
        body = '<nav><a href="#find">Look up</a></nav><p><a href="#find">Find something</a></p>'
        self.assertTrue(problems("duplicate-action", "", body))

    def test_different_targets_pass_and_a_reason_excuses(self):
        self.assertEqual(problems("duplicate-action", "", '<a href="#a">One</a> <a href="#b">Two</a>'), [])
        excused = (
            '<div data-dup-ok="the tab bar also shows it"><a href="#find">Look up</a></div><a href="#find">Find</a>'
        )
        self.assertEqual(problems("duplicate-action", "", excused), [])


class DuplicateActionJobNavigation(unittest.TestCase):
    NAV = (
        '<nav data-nav-level="job"><a href="#pick">Pick list</a>'
        '<button aria-controls="jobmenu" aria-expanded="true">More</button></nav>'
        '<div id="jobmenu" role="menu"><a href="#repairs" role="menuitem">Repairs</a></div>'
    )

    def test_a_content_control_going_where_a_job_entry_goes_is_not_a_duplicate(self):
        body = self.NAV + '<p><a href="#pick">Pick list</a> <a href="#repairs">Repairs</a></p>'
        self.assertEqual(problems("duplicate-action", "", body), [])

    def test_two_content_controls_going_to_one_place_are_still_a_duplicate(self):
        body = self.NAV + '<p><a href="#find">Look up</a></p><p><a href="#find">Find something</a></p>'
        self.assertTrue(problems("duplicate-action", "", body))


class DuplicateActionHome(unittest.TestCase):
    BODY = '<header><a href="#home" data-home>Home</a><a href="#home">Hatch Valley Layout</a></header>'

    def test_the_layout_name_and_the_home_control_both_going_home_are_fine(self):
        self.assertEqual(problems("duplicate-action", "", self.BODY), [])

    def test_two_other_links_to_one_view_are_still_flagged(self):
        body = '<header><a href="#find">Look up</a><a href="#find">Search</a></header>'
        self.assertTrue(problems("duplicate-action", "", body))


class RepeatInAPicker(unittest.TestCase):
    PICKER = (
        '<div data-card><button aria-haspopup="listbox" aria-expanded="true">Santa Fe Railway</button>'
        '<ul role="listbox"><li role="option">Santa Fe Railway</li><li role="option">Union Pacific</li></ul></div>'
    )

    def test_the_selected_value_among_the_options_is_not_a_repeat(self):
        self.assertEqual(problems("repeat", "", self.PICKER), [])

    def test_the_same_words_twice_in_a_card_are_still_a_repeat(self):
        self.assertTrue(problems("repeat", "", "<div data-card><p>Santa Fe Railway</p><p>Santa Fe Railway</p></div>"))


class ContentFirst(unittest.TestCase):
    def test_content_below_the_top_third_is_flagged(self):
        body = '<div style="height:500px">Header stuff</div><h2 data-region="content">Results</h2><ul><li>One</li></ul>'
        self.assertTrue(problems("content-first", "", body))

    def test_wrapping_view_tabs_are_flagged(self):
        css = ".tabs a {display: inline-block; width: 150px}"
        body = '<div class="tabs" data-nav-level="view"><a href="#a">One</a><a href="#b">Two</a><a href="#c">Three</a></div><h2>Results</h2>'
        self.assertTrue(problems("content-first", css, body))

    def test_a_pressed_tab_drawn_two_pixels_lower_is_on_the_same_row(self):
        css = ".tabs a {display: inline-block; padding: 12px} .tabs a.on {position: relative; top: 2px}"
        body = '<div class="tabs" data-nav-level="view"><a href="#a">One</a><a class="on" href="#b">Two</a><a href="#c">Three</a></div><h2>Results</h2>'
        self.assertEqual(problems("content-first", css, body), [])

    def test_content_near_the_top_passes(self):
        self.assertEqual(problems("content-first", "", "<h2>Results</h2><ul><li>One</li></ul>"), [])


class EachPageStartsFromTheStartSettings(unittest.TestCase):
    PAGE = (
        '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title>'
        "<script>if (localStorage.getItem('dim')) document.documentElement.classList.add('dim')</script>"
        "<style>body {margin: 16px; font: 18px sans-serif} .chip {background: #eee} .dim .chip {background: #888}</style>"
        '</head><body><main><h1>T</h1><nav><a href="#a">A</a> <a href="#b">B</a></nav>'
        "<button data-control=\"dim\" onclick=\"localStorage.setItem('dim', '1')\">Dim</button>"
        '<span data-component="filter-chip" class="chip">Chip</span></main></body></html>'
    )

    def test_a_setting_the_click_pass_stored_on_one_view_does_not_carry_into_the_next(self):
        options = ("--widths", "1280", "--deep-widths", "1280", "--themes", "light", "--looks", "a", "--jobs", "1")
        lines = run_tool(self.PAGE, *options, "--checks", "component-style,dead-control")
        self.assertEqual(of_check(lines, "component-style"), [])


class RawLink(unittest.TestCase):
    def test_a_link_in_the_browsers_own_style_is_flagged(self):
        self.assertTrue(problems("raw-link", "", '<a href="#x">Plain link</a>'))

    def test_a_styled_link_passes(self):
        css = "a {color: #123; text-decoration: none; padding: 8px; background: #eee}"
        self.assertEqual(problems("raw-link", css, '<a href="#x">Styled link</a>'), [])


class Autofocus(unittest.TestCase):
    def test_a_field_that_takes_focus_as_the_page_loads_is_flagged(self):
        self.assertTrue(problems("autofocus", "", '<input aria-label="Find a car" autofocus>'))

    def test_a_field_in_a_dialog_may_take_focus(self):
        self.assertEqual(problems("autofocus", "", '<dialog open><input aria-label="Name" autofocus></dialog>'), [])

    def test_a_field_in_a_popover_may_take_focus(self):
        body = '<div popover style="display: block"><input aria-label="Name" autofocus></div>'
        self.assertEqual(problems("autofocus", "", body), [])


class TooltipOnly(unittest.TestCase):
    def test_words_found_only_in_a_tooltip_are_flagged(self):
        self.assertTrue(problems("tooltip-only", "", '<button title="Stops every train">Stop</button>'))

    def test_a_title_on_a_drawing_is_flagged(self):
        self.assertTrue(problems("tooltip-only", "", '<svg width="50" height="50" title="Yard"></svg>'))

    def test_a_tooltip_that_repeats_what_is_typed_in_a_field_passes(self):
        self.assertEqual(problems("tooltip-only", "", '<input value="Santa Fe" title="Santa Fe">'), [])

    def test_a_tooltip_that_repeats_the_words_on_screen_passes(self):
        self.assertEqual(problems("tooltip-only", "", '<p title="Santa Fe Railway">Santa Fe  Railway</p>'), [])

    def test_a_frame_may_be_named_by_its_title(self):
        self.assertEqual(problems("tooltip-only", "", '<iframe title="Yard camera" srcdoc="Yard"></iframe>'), [])


class SkipLink(unittest.TestCase):
    CSS = ".skip {position: absolute; left: %s} .skip:focus {left: 0; top: 0; padding: 12px; background: #fff}"
    BODY = '%s<nav><a href="#roster">Roster</a></nav><main id="content"><a href="#cars">Cars</a></main>'
    LINK = '<a class="skip" href="#content">Skip to the main content</a>'

    def found(self, body, css=""):
        page = PAGE % (f"<style>{css}</style>" + body)
        return of_check(run_tool(page, *options_for("skip-link", "412")), "skip-link")

    def test_navigation_with_no_skip_link_before_it_is_flagged(self):
        self.assertTrue(self.found(self.BODY % ""))

    def test_a_skip_link_that_comes_into_view_with_focus_passes(self):
        self.assertEqual(self.found(self.BODY % self.LINK, self.CSS % "-999px"), [])

    def test_a_skip_link_hidden_by_opacity_until_focus_passes(self):
        css = ".skip {opacity: 0} .skip:focus {opacity: 1}"
        self.assertEqual(self.found(self.BODY % self.LINK, css), [])

    def test_a_skip_link_that_stays_out_of_view_is_flagged(self):
        css = ".skip {position: absolute; left: -999px}"
        self.assertIn("out of view", "".join(self.found(self.BODY % self.LINK, css)))

    def test_a_skip_link_that_fades_in_passes(self):
        css = ".skip {opacity: 0; transition: opacity .2s} .skip:focus {opacity: 1}"
        self.assertEqual(self.found(self.BODY % self.LINK, css), [])

    def test_a_skip_link_that_stays_clipped_or_inside_a_transparent_box_is_flagged(self):
        self.assertTrue(self.found(self.BODY % self.LINK, ".skip {clip-path: inset(50%)}"))
        self.assertTrue(self.found(self.BODY % f'<div style="opacity: 0">{self.LINK}</div>'))

    def test_a_skip_link_under_a_fixed_bar_is_flagged(self):
        bar = '<div style="position: fixed; inset: 0 0 auto; height: 90px; background: #ddd"></div>'
        self.assertIn("under", "".join(self.found(self.BODY % (self.LINK + bar))))

    def test_a_skip_link_to_nothing_is_flagged(self):
        self.assertTrue(self.found(self.BODY % self.LINK.replace("#content", "#gone")))

    def test_a_page_whose_first_control_is_in_its_main_content_needs_none(self):
        self.assertEqual(self.found('<main><a href="#cars">Cars</a></main>'), [])


class ViewsToVisit(unittest.TestCase):
    TINY = '<p style="font-size: 8px">Tiny words</p>'

    def test_a_view_in_a_main_element_of_its_own_is_visited(self):
        script = "<script>if (location.hash === '#yard') {yard.hidden = false; home.hidden = true}</script>"
        body = f'<nav><a href="#yard">Yard</a></nav><main id="home"></main><main id="yard" hidden>{self.TINY}</main>'
        found = of_check(run_tool(PAGE % (body + script), *options_for("min-text", "412")), "min-text")
        self.assertIn("#yard", "".join(found))

    def test_the_target_of_a_skip_link_is_not_visited_as_a_view(self):
        body = f'<a href="#content">Skip to the main content</a><main id="content">{self.TINY}</main>'
        found = of_check(run_tool(PAGE % body, *options_for("min-text", "412")), "min-text")
        self.assertTrue(found)
        self.assertNotIn("#content", "".join(found))


class NewTab(unittest.TestCase):
    LINK = '<a href="https://example.com/" target="_blank">Manual%s</a>'

    def test_a_link_that_opens_a_new_tab_unannounced_is_flagged(self):
        self.assertTrue(problems("new-tab", "", self.LINK % ""))

    def test_a_warning_in_words_passes(self):
        self.assertEqual(problems("new-tab", "", self.LINK % " <span data-new-tab>(opens a new tab)</span>"), [])

    def test_a_picture_named_for_screen_readers_passes(self):
        icon = '<svg data-new-tab role="img" aria-label="opens a new tab" width="16" height="16"></svg>'
        self.assertEqual(problems("new-tab", "", self.LINK % icon), [])

    def test_a_picture_with_no_name_is_flagged(self):
        self.assertTrue(problems("new-tab", "", self.LINK % '<svg data-new-tab width="16" height="16"></svg>'))

    def test_a_picture_named_by_its_alt_text_passes(self):
        picture = '<img data-new-tab alt="opens a new tab" width="16" height="16" src="data:image/gif;base64,R0lGODlhAQABAAAAACw=">'
        self.assertEqual(problems("new-tab", "", self.LINK % picture), [])

    def test_a_warning_only_screen_readers_get_is_flagged(self):
        css = "span {position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0, 0, 0, 0)}"
        self.assertTrue(problems("new-tab", css, self.LINK % "<span data-new-tab>(opens a new tab)</span>"))

    def test_a_link_in_the_same_tab_needs_no_warning(self):
        self.assertEqual(problems("new-tab", "", '<a href="#cars">Cars</a>'), [])


class ButtonOnADarkPage(unittest.TestCase):
    """This page uses the browser's dark default background."""

    BODY = '<button data-control="a">Go</button>'
    CSS = ":root {color-scheme: dark} button {background: none; border: 1px solid %s; cursor: pointer}"

    def test_a_button_with_a_light_border_passes(self):
        self.assertEqual(problems("affordance", self.CSS % "#eee", self.BODY), [])

    def test_a_button_with_a_border_as_dark_as_the_page_is_flagged(self):
        self.assertTrue(problems("affordance", self.CSS % "#333", self.BODY))


class TextOutsideBox(unittest.TestCase):
    CSS = "button {width: 70px; white-space: nowrap; font: 16px sans-serif}"

    def test_text_sticking_out_of_its_tile_is_flagged(self):
        self.assertTrue(problems("text-outside-box", self.CSS, "<button>NODE-RED AUTOMATIONS</button>"))

    def test_text_inside_passes(self):
        self.assertEqual(problems("text-outside-box", self.CSS, "<button>Short</button>"), [])


class ScrolledList(unittest.TestCase):
    """The page has a scrolling list of links and a button below the list. The list shows two links and half of the third."""

    CSS = "body {font: 16px sans-serif} .list {height: 110px; overflow: auto; border: 1px solid; background: #eee} a {display: block; height: 44px} %s"
    BODY = '<div class="list" tabindex="0"><a href="#a">Arrivals</a><a href="#b">Boxcars</a><a href="#c">Cabooses</a><a href="#d">Depots</a></div><button>Save</button>'

    def test_links_that_are_scrolled_out_of_the_list_pass(self):
        for check in ("overlap", "text-outside-box"):
            with self.subTest(check):
                self.assertEqual(problems(check, self.CSS % "", self.BODY), [])

    def test_a_button_on_top_of_a_link_that_shows_is_flagged(self):
        found = problems("overlap", self.CSS % "button {display: block; margin-top: -100px}", self.BODY)
        self.assertIn('a "Arrivals" and button "Save"', "".join(found))

    def test_a_long_name_that_sticks_out_of_its_tile_in_the_list_is_flagged(self):
        css = self.CSS % "a {width: 40px; white-space: nowrap; border: 1px solid}"
        self.assertIn('"Arrivals"', "".join(problems("text-outside-box", css, self.BODY)))

    def test_a_list_that_sticks_out_of_its_card_is_flagged(self):
        css = self.CSS % ".card {height: 60px; border: 1px solid} .list {border: 0; background: none}"
        self.assertIn('"Cabooses"', "".join(problems("text-outside-box", css, f'<div class="card">{self.BODY}</div>')))


class TextOverPicture(unittest.TestCase):
    CSS = '.pic {position: relative; width: 120px; height: 90px; background: #456 url("data:image/gif;base64,R0lGODlhAQABAAAAACw=")} .band {position: absolute; left: 0; bottom: 8px; width: %s; background: #000; color: #fff; font: bold 16px sans-serif; white-space: nowrap}'
    BODY = '<div class="pic" role="img" aria-label="Photo"><span class="band">%s</span></div>'

    def test_a_band_wider_than_its_picture_is_flagged(self):
        found = problems("text-outside-box", self.CSS % "170px", self.BODY % "PLACEHOLDER")
        self.assertTrue(found and "picture" in found[0])

    def test_a_band_inside_the_picture_passes(self):
        self.assertEqual(problems("text-outside-box", self.CSS % "120px", self.BODY % "PHOTO"), [])


class TexturedPanelIsNotAPicture(unittest.TestCase):
    CSS = '.panel {position: relative; width: 120px; height: 90px; background: #456 url("data:image/gif;base64,R0lGODlhAQABAAAAACw=")} .band {position: absolute; left: 0; bottom: 8px; width: 170px; background: #000; color: #fff; font: bold 16px sans-serif; white-space: nowrap}'

    def test_a_textured_panel_with_a_data_surface_is_not_judged_as_a_picture(self):
        body = '<div class="panel" data-surface="wall"><span class="band">PLACEHOLDER</span></div>'
        found = problems("text-outside-box", self.CSS, body)
        self.assertEqual([m for m in found if "picture" in m], [])

    def test_a_textured_panel_holding_controls_is_not_judged_as_a_picture(self):
        body = '<div class="panel"><button data-control="a">Go</button><span class="band">PLACEHOLDER</span></div>'
        self.assertEqual([m for m in problems("text-outside-box", self.CSS, body) if "picture" in m], [])


class PartOverText(unittest.TestCase):
    CSS = "button {position: relative; width: 200px; height: 48px} .bat {position: absolute; left: 20px; top: 8px; width: 40px; height: 30px; background: #888}"

    def test_a_painted_part_lying_over_the_label_is_flagged(self):
        self.assertTrue(
            problems("part-over-text", self.CSS, '<button>Supplies label<span class="bat"></span></button>')
        )

    def test_a_part_beside_the_label_passes(self):
        css = self.CSS.replace("left: 20px", "left: 150px")
        self.assertEqual(problems("part-over-text", css, '<button>Supplies<span class="bat"></span></button>'), [])


class Units(unittest.TestCase):
    def options(self):
        return ["--widths", "412", "--themes", "light", "--looks", "a", "--checks", "units", "--jobs", "1"]

    def test_everyday_in_is_not_an_inch_value(self):
        lines = run_tool(HEAD % ("", "<p>3 in yard. Track 2 in use.</p>"), *self.options())
        self.assertEqual([line for line in of_check(lines, "units") if "inch value" in line], [])

    def test_a_length_in_inches_is_flagged_with_centimeters_chosen(self):
        lines = run_tool(HEAD % ("", "<p>Car length 6 in. over the couplers</p>"), *self.options())
        self.assertTrue([line for line in of_check(lines, "units") if "inch value" in line], lines)


class BadReference(unittest.TestCase):
    def test_a_job_nav_control_whose_target_is_not_a_selector_does_not_stop_the_scan(self):
        """run_tool fails on any tool error, so a crash in the scan fails this test."""
        body = '<nav data-nav-level="job"><button data-opens="1more">More</button></nav><button>Save</button>'
        self.assertEqual(problems("duplicate-action", "", body), [])


class FieldHint(unittest.TestCase):
    def test_an_empty_field_with_no_hint_is_flagged(self):
        self.assertTrue(problems("field-hint", "", '<input type="text">'))

    def test_a_placeholder_or_a_label_passes(self):
        self.assertEqual(problems("field-hint", "", '<input type="text" placeholder="Road number…">'), [])
        self.assertEqual(problems("field-hint", "", '<label>Name <input type="text"></label>'), [])

    def test_a_search_hint_must_end_in_an_ellipsis(self):
        self.assertTrue(problems("field-hint", "", '<input type="search" placeholder="Search">'))
        self.assertEqual(problems("field-hint", "", '<input type="search" placeholder="Search…">'), [])

    def test_a_data_hints_list_that_is_not_json_is_flagged(self):
        body = '<label>Road <input type="text" placeholder="Road…" data-hints=\'["Santa Fe",]\'></label>'
        found = problems("field-hint", "", body)
        self.assertTrue([m for m in found if "not a JSON list" in m], found)

    def test_only_the_variant_that_overflows_is_flagged(self):
        hints = '["Road number…", "Label or road…", "An example hint far too long for this narrow field…"]'
        body = f'<input type="search" style="width:150px;font:16px sans-serif" placeholder="Road number…" data-hints=\'{hints}\'>'
        found = [line for line in problems("field-hint", "", body) if "wider than its field" in line]
        self.assertEqual(len(found), 1)
        self.assertIn("far too long", found[0])


class TextInAHiddenBox(unittest.TestCase):
    # A page can hide a heading from sight and still let a screen reader read it. To do that, pages usually put the
    # heading in a box only 1 px wide. The box is too narrow to show the words.
    HIDDEN = "main {padding: 16px} .sr {position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap}"
    BODY = (
        '<h2 class="sr"><label for="find">Search the whole roster</label></h2><input id="find">'
        '<table><thead class="sr"><tr><th>Road number of the car</th></tr></thead><tbody><tr><td>12</td></tr></tbody></table>'
    )

    def test_text_inside_a_hidden_box_is_not_reported(self):
        for check in ("clipped", "reflow", "long-language"):
            with self.subTest(check):
                self.assertEqual(problems(check, self.HIDDEN, self.BODY), [])

    def test_every_way_to_clip_a_box_to_nothing_hides_its_text(self):
        css = ".cut {width: 40px; overflow: hidden; white-space: nowrap; clip-path: %s}"
        body = '<div class="cut"><span>Search the whole roster</span></div>'
        for clip in ("inset(50% 0)", "inset(60%)", "inset(0 50%)", "inset(100% 0 0)"):
            with self.subTest(clip):
                self.assertEqual(problems("clipped", css % clip, body), [])

        for clip in ("inset(10%)", "inset(50% 0 0 0)"):
            with self.subTest(clip):
                self.assertTrue(problems("clipped", css % clip, body))

    def test_the_other_usual_ways_to_hide_a_box_hide_its_text_too(self):
        body = '<div class="sr"><span>Search the whole roster</span></div>'
        base = ".sr {position: absolute; width: 1px; height: 1px; overflow: hidden; white-space: nowrap; %s}"
        with self.subTest("a box of 1px"):
            self.assertEqual(problems("clipped", base % "clip: auto", body), [])

    def test_clip_hides_the_text_of_a_placed_box_of_any_size(self):
        body = '<div class="sr"><span>Search the whole roster</span></div>'
        css = (
            ".sr {width: 40px; height: 20px; overflow: hidden; white-space: nowrap; clip: rect(1px, 1px, 1px, 1px); %s}"
        )
        self.assertEqual(problems("clipped", css % "position: absolute", body), [])
        self.assertTrue(problems("clipped", css % "position: static", body))

    def test_a_small_box_that_is_not_placed_or_has_no_box_of_its_own_is_still_reported(self):
        cases = {
            ".c {width: 1px; height: 1px; overflow: hidden}": "<span>Search the whole roster</span>",
            "main {width: 40px; overflow: hidden} p {white-space: nowrap} .c {display: contents; position: relative; overflow: hidden}": "<p>Search the whole roster</p>",
        }
        for css, text in cases.items():
            with self.subTest(css):
                self.assertTrue(problems("clipped", css, f'<div class="c">{text}</div>'))

    def test_a_flat_box_that_cuts_off_its_text_is_still_reported(self):
        body = '<div class="c"><p>Search the whole roster</p></div>'
        for css in (".c {height: 0; overflow: hidden}", ".c {position: relative; height: 0; overflow: hidden}"):
            with self.subTest(css):
                self.assertTrue(problems("clipped", css, body))

    def test_a_box_that_a_person_can_see_and_that_cuts_off_its_text_is_still_reported(self):
        css = ".cut {width: 40px; overflow: hidden; white-space: nowrap}"
        self.assertTrue(problems("clipped", css, '<div class="cut"><span>Search the whole roster</span></div>'))


class BrokenWordDigits(unittest.TestCase):
    def test_a_wheel_arrangement_split_at_its_hyphens_is_flagged(self):
        css = "p {width: 36px; font: 18px sans-serif; overflow-wrap: anywhere}"
        self.assertTrue(problems("broken-word", css, "<p>4-8-4</p>"))


def pseudo_localized(body, selector):
    """The text of `selector` once the long shape has pseudo-localized the page."""
    server = Server()
    try:
        with tempfile.TemporaryDirectory() as folder, sync_playwright() as playwright:
            page_file = Path(folder) / "t.html"
            page_file.write_text(PAGE % body, encoding="utf-8")
            url = server.add(page_file)
            browser = playwright[BROWSER].launch()
            ctx = browser.new_context()
            long_language.serve_library(ctx)
            page = ctx.new_page()
            page.goto(url)
            long_language.load_library(page)
            js(page, "pseudoLocalize('accented')")
            text = page.eval_on_selector(selector, "e => e.placeholder || e.innerText")
            browser.close()
            return text
    finally:
        server.close()


class LongLanguage(unittest.TestCase):
    # Whether a label fits its box depends on the font. `sans-serif` is a different font on each computer. These tests ask
    # for Arial. If a Linux computer has no Arial, it usually picks a font with the same letter widths.

    def test_a_label_that_only_overflows_when_longer_is_flagged_for_that_pass(self):
        css = "button {width: 100px; white-space: nowrap; font: 16px Arial}"
        found = problems("long-language", css, "<button>Dispatcher</button>")
        self.assertTrue(any("text-outside-box" in line and "long text, pseudo-localized" in line for line in found))

    def test_rows_of_a_scrolling_list_are_not_clipped_ink(self):
        """A list that scrolls hides nothing for good, whatever shape its text takes."""
        rows = "".join(f"<li>Row {n}</li>" for n in range(8))
        found = problems("long-language", "ul {height: 100px; overflow: auto}", f"<ul>{rows}</ul>")
        self.assertEqual([line for line in found if "ink-clipped" in line], [])

    def test_a_four_letter_label_is_drawn_three_times_as_long(self):
        """W3C, "Text size in translation": a label of up to 10 characters grows to 200-300% ("Save", "Speichern")."""
        self.assertEqual(len(pseudo_localized("<button>Save</button>", "button")), 12)

    def test_text_marked_as_not_for_translation_keeps_its_letters(self):
        """A road name such as "CNW" is the same in every language. A translator leaves a word marked `translate="no"`
        as it is."""
        self.assertEqual(pseudo_localized('<p translate="no"><span>CNW</span></p>', "p"), "CNW")
        self.assertEqual(pseudo_localized('<input translate="NO" placeholder="CNW">', "input"), "CNW")
        nested = '<div translate="no"><p translate="yes">Save</p></div>'
        self.assertEqual(len(pseudo_localized(nested, "p")), 12)
        self.assertEqual(pseudo_localized('<div translate="no"><p translate="maybe">CNW</p></div>', "p"), "CNW")

    def test_a_road_name_on_a_narrow_plate_is_not_split_by_made_up_text(self):
        css = "main {padding: 16px} .p {width: 48px; font: 16px Arial; overflow-wrap: anywhere}"
        self.assertEqual(problems("long-language", css, '<div class="p" translate="no">CNW</div>'), [])
        found = problems("long-language", css, '<div class="p">CNW</div>')
        self.assertTrue(any("broken-word" in line for line in found))

    def test_running_text_grows_by_about_a_third(self):
        text = "Write the road number on the card before the car goes back to the yard track."
        self.assertEqual(len(pseudo_localized(f"<p>{text}</p>", "p")), round(len(text) * 1.3))

    def test_a_label_that_fits_once_but_not_three_times_is_flagged(self):
        css = "button {width: 100px; white-space: nowrap; font: 16px Arial}"
        found = problems("long-language", css, "<button>Save</button>")
        self.assertTrue(any("text-outside-box" in line and "long text, pseudo-localized" in line for line in found))

    def test_short_cjk_text_that_leaves_a_control_too_small_is_flagged_for_that_shape(self):
        css = "button {padding: 0; border: 1px solid #000; height: 48px; font: 16px Arial}"
        found = problems("long-language", css, "<button>Dispatcher</button>")
        self.assertTrue(any("touch-target" in line and "short text, CJK" in line for line in found))

    def test_tall_marks_clipped_by_a_short_line_box_are_flagged_for_that_shape(self):
        css = ".l {height: 14px; overflow: hidden; font: 16px/14px Arial}"
        found = problems("long-language", css, '<div class="l">Label</div>')
        self.assertTrue(any("ink-clipped" in line and "tall text, stacked marks" in line for line in found))
        # The accented letters of the long shape stand taller too, and are clipped by the same line box.
        self.assertTrue(any("ink-clipped" in line and "long text, pseudo-localized" in line for line in found))

    def test_a_part_placed_from_the_start_edge_that_leaves_the_window_right_to_left_is_flagged_for_that_shape(self):
        css = ".c {position: absolute; left: 20px; top: 80px; width: 200px; height: 40px} .r {position: absolute; inset-inline-start: 150px; width: 150px}"
        found = problems("long-language", css, '<div class="c"><span class="r">Road name</span></div>')
        self.assertTrue(any("[edge]" in line and "right to left" in line for line in found))
        self.assertTrue(
            all(
                "right to left" not in line
                for line in problems(
                    "long-language",
                    "main {padding: 16px} .c {width: 200px}",
                    '<div class="c"><span>Road name</span></div>',
                )
            )
        )


if __name__ == "__main__":
    unittest.main()
