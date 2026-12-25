"""Regression tests for the pixel-contrast check, run against small pages.

    python -m unittest discover tools/screen-check/tests

They start a browser, so they need the tool's requirements installed.
"""

import math
import unittest
from pathlib import Path
from urllib.parse import quote

from playwright.sync_api import sync_playwright
from run_tool import BROWSER, of_check, run_tool
from screencheck import pixel
from screencheck.session import js

CHECK = Path(__file__).resolve().parent.parent / "check.py"
DARK_PICTURE = (
    '<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><path d="M0 0h400v200H0z" fill="#203040"/></svg>'
)
PAGE_SVG = '<svg width="300" height="60"><text x="10" y="40" fill="#fff" font-size="22">Mark</text></svg>'
PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {{ margin: 0; font: 18px sans-serif }}
.dark {{ position: relative; width: 300px; height: 60px; margin: 10px;
  background: repeating-linear-gradient(0deg, #202840 0 10px, #283050 10px 20px) }}
.dark svg {{ position: absolute; left: 0; top: 0 }}
.dark span {{ position: absolute; left: 10px; top: 10px; color: {ink} }}
</style></head><body><main><h1>T</h1>
<div class="dark">{svg}
<span>Label</span></div></main></body></html>"""


def pixel_lines(html):
    """The pixel-contrast problem lines the tool prints for a page."""
    lines = run_tool(
        html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast", "--jobs", "1"
    )
    return of_check(lines, "pixel-contrast")


def found_in(html):
    """Runs the tool on a page. Returns the contrast problems and the messages about text that was not measured."""
    lines = run_tool(html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast")
    return of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")


class PixelContrast(unittest.TestCase):
    def test_drawn_text_under_html_text_is_not_mistaken_for_background(self):
        """SVG letters get their color from fill, so hiding only the HTML text would leave them showing.

        White HTML text over the letters would then measure 1.00:1.
        """
        self.assertEqual(pixel_lines(PAGE.format(svg=PAGE_SVG, ink="#fff")), [])

    def test_the_text_color_is_read_before_it_is_hidden(self):
        """The checker makes text transparent to see what is behind it.

        If it read the text color after that step, it would report a contrast of 1.00:1. The real contrast of the
        text in this test is about 14:1.
        """
        self.assertEqual(pixel_lines(PAGE.format(svg=PAGE_SVG, ink="rgba(255, 255, 255, 1)")), [])

    def test_text_the_color_of_the_background_is_flagged(self):
        lines = pixel_lines(PAGE.format(svg=PAGE_SVG, ink="#283050"))
        self.assertTrue(lines and "Label" in lines[0])

    def test_text_cut_off_at_the_bottom_of_an_open_list_is_not_measured_against_its_border(self):
        """A picker list scrolls inside a thick border; a row cut off by the list's bottom edge shows only above
        the border, so the border (as dark as the text) is not its background."""
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .list {width: 300px; height: 61px; overflow: auto; margin: 10px;"
            " border: 0 solid #000; border-block-end-width: 8px; background: linear-gradient(#fff, #fff)}"
            " .row {height: 44px; padding: 0 10px; line-height: 44px; color: #000}"
            '</style></head><body><main><h1>T</h1><div class="list" role="menu">'
            '<div class="row">Boxcar</div><div class="row">Reefer</div><div class="row">Caboose</div></div>'
            "</main></body></html>"
        )
        self.assertEqual(pixel_lines(html), [])

    def test_fill_color_is_used_when_color_is_transparent(self):
        """Gradient text has color transparent and a visible text fill: it is measured by the fill."""
        html = PAGE.format(svg=PAGE_SVG, ink="transparent").replace(
            "</style>", ".dark span {-webkit-text-fill-color: #fff}</style>"
        )
        self.assertEqual(pixel_lines(html), [])


FIELD_PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {{ margin: 0; font: 18px sans-serif }}
.paper {{ padding: 10px; background: repeating-linear-gradient(0deg, #f4efe0 0 10px, #ece6d4 10px 20px) }}
input {{ font: inherit; padding: 6px; border: 1px solid #333; background: transparent; color: #222 }}
input::placeholder {{ color: {hint} }}
</style></head><body><main><h1>T</h1><div class="paper">
<label>Length <input id="len" {attrs}></label></div></main></body></html>"""


class ManyTexts(unittest.TestCase):
    def test_an_unreadable_line_after_hundreds_of_readable_ones_is_still_found(self):
        lines = "".join(f"<p>Line {n}</p>" for n in range(450))
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .panel {color: #fff; padding: 8px;"
            " background: linear-gradient(#203040, #283850)} .bad {color: #24344a}</style></head><body><main><h1>T</h1>"
            f'<div class="panel">{lines}<p class="bad">Unreadable last line</p></div></main></body></html>'
        )
        self.assertTrue(any("Unreadable last line" in line for line in pixel_lines(html)))


class TextInsideAScrollArea(unittest.TestCase):
    def test_text_scrolled_out_of_sight_in_a_list_is_said_to_be_unmeasured(self):
        """The tool cannot see the text, so the run reports that the text was not measured."""
        rows = (
            "".join(f'<div class="row">Row {n}</div>' for n in range(10))
            + '<div class="row bad">Row 11 unreadable</div>'
        )
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .list {height: 120px; overflow: auto; color: #fff;"
            " background: linear-gradient(#203040, #283850)} .row {height: 30px} .bad {color: #24344a}</style></head>"
            f'<body><main><h1>T</h1><div class="list" tabindex="0">{rows}</div></main></body></html>'
        )
        lines = run_tool(html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast")
        cut = [line for line in of_check(lines, "cut-short") if "scrolled out of sight" in line]
        self.assertEqual(len(cut), 1, lines)
        self.assertIn("7 texts", cut[0])  # rows 4 to 10 lie below the list's fold


class TwoPanelsThatOpenOverOnePage(unittest.TestCase):
    """The Size button and the Spacing button open panels that cover the heading and a drawing."""

    HTML = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {{margin: 0; font: 16px sans-serif}} .openers {{position: absolute; top: 200px}} p {{margin: 0; height: 60px}}
.panel {{position: absolute; top: 0; left: 0; width: 300px; height: 180px; color: #fff;
background: linear-gradient(#203040, #283850)}} #spacing .last {{color: {last}}}</style></head><body><main>
<div class="panel" id="size" role="group" hidden><p>Size <button data-control="larger">Larger</button></p>
<p>Arrivals</p><p class="last">None</p></div>
<div class="panel" id="spacing" role="group" hidden><p>Spacing <button data-control="wider">Wider</button></p>
<p>Arrivals</p><p class="last">None</p></div>
<h1>Arrivals</h1><p>Due</p><svg width="200" height="40"><path d="M0 0h200v40H0z" fill="#203040"/>
<text x="10" y="25" fill="#fff">Main line</text></svg><div class="openers">
<button data-control="open-size" aria-expanded="false" onclick="size.hidden = false">Size</button>
<button data-control="open-spacing" aria-expanded="false" onclick="spacing.hidden = false">Spacing</button></div>
</main></body></html>"""

    def lines_for(self, last):
        return self.found_in(self.HTML.format(last=last))

    def found_in(self, html):
        # The tool opens panels only if it runs a layout check. `clipped` is a layout check.
        options = ("--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast,clipped")
        lines = run_tool(html, *options, "--simulated")
        return of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")

    def test_text_that_was_checked_before_the_panel_opened_passes(self):
        self.assertEqual(self.lines_for("#fff"), [])

    def test_a_faint_line_is_flagged_when_another_panel_has_the_same_words(self):
        self.assertIn('p.last "None"', "".join(self.lines_for("#24344a")))

    def test_a_drawn_label_that_a_panel_reveals_out_of_sight_is_reported(self):
        label = (
            '<div style="height: 20px; overflow: auto"><p></p><svg width="200" height="40">'
            '<text x="10" y="25" fill="#fff">Siding</text></svg></div></div>'
        )
        html = self.HTML.format(last="#fff").replace(
            '<p class="last">None</p></div>', '<p class="last">None</p>' + label, 1
        )
        found = self.found_in(html)
        self.assertEqual(len(found), 1, found)
        self.assertIn('"Siding"', found[0])


class TextUnderAnOverlay(unittest.TestCase):
    def test_faint_text_under_a_link_stretched_over_its_card_is_flagged(self):
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .card {position: relative; padding: 12px; color: #2a3a50;"
            " background: linear-gradient(#203040, #283850)} .card a {position: absolute; inset: 0}</style></head>"
            '<body><main><h1>T</h1><div class="card"><span>Faint words</span><a href="#x" aria-label="Open"></a></div>'
            "</main></body></html>"
        )
        lines = run_tool(html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast")
        found = of_check(lines, "pixel-contrast")
        self.assertTrue([line for line in found if "Faint words" in line], lines)


class TextUnderAnOpenPanel(unittest.TestCase):
    """The Size button opens a panel that covers the heading and a label in a drawing."""

    HTML = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {{margin: 0; font: 16px sans-serif}} h1 {{margin: 0; width: 200px; color: #000}} button {{position: absolute; top: 200px}}
.panel {{position: absolute; top: 0; left: 0; width: 300px; height: 180px; color: #fff;
background: linear-gradient(#203040, #283850)}} .panel button {{position: static}} .cover {{position: absolute; inset: 40px 0 0; background: #203040}}
</style></head><body><main><h1>Arrivals</h1><svg width="200" height="40"><path d="M0 0h200v40H0z" fill="#203040"/>
<text x="10" y="25" fill="#fff">Main line</text></svg><div class="panel" id="size" role="group" hidden>
<p>Size <button data-control="larger">Larger</button></p>{inside}</div>
<button data-control="open-size" aria-expanded="false" onclick="size.hidden = false">Size</button></main></body></html>"""

    def lines_for(self, inside, html=None):
        return self.found_on((html or self.HTML).format(inside=inside))

    def found_on(self, page):
        # The tool opens panels only if it runs a layout check. `clipped` is a layout check.
        options = ("--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast,clipped")
        lines = run_tool(page, *options, "--simulated")
        return of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")

    def test_text_that_was_on_the_page_before_the_panel_covered_it_passes(self):
        self.assertEqual(self.lines_for(""), [])

    def test_covered_text_that_the_browser_cannot_point_at_is_not_measured(self):
        # elementsFromPoint returns the elements at a point of the window. A page can keep covered text out of that list
        # in three ways: the `inert` attribute, a modal dialog, and `pointer-events: none`. When a person presses Tab in
        # an open panel, many pages move the focus only to controls in that panel. To do this, a page can make
        # everything outside the panel inert. A page can also open the panel as a modal dialog.
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>body {{margin: 0; font: 16px'
            " sans-serif}} main {{height: 400px; color: #fff; background: linear-gradient(#203040, #283850)}} h1 {{margin: 0;"
            " width: 200px; {css}}} .panel {{position: absolute; top: 0; left: 0; width: 300px; height: 180px; margin: 0;"
            " padding: 0; border: 0; background: #fff}} ::backdrop {{opacity: 0}} #open {{position: absolute; top: 200px}}"
            '</style></head><body><main><h1>Arrivals</h1></main><{tag} class="panel" id="size" role="group" {hidden}>'
            '<button data-control="larger">Larger</button></{tag}><button id="open" data-control="open-size"'
            ' aria-expanded="false" onclick="{click}">Size</button></body></html>'
        )
        inert = "size.hidden = false; document.querySelector('main').inert = true"
        pages = {
            "inert": html.format(css="", tag="div", hidden="hidden", click=inert),
            "modal dialog": html.format(css="", tag="dialog", hidden="", click="size.showModal()"),
            "no pointer": html.format(
                css="pointer-events: none !important", tag="div", hidden="hidden", click="size.hidden = false"
            ),
        }
        for name, page in pages.items():
            with self.subTest(name):
                self.assertEqual(self.found_on(page), [])

    def test_measuring_leaves_no_style_attribute_behind(self):
        with sync_playwright() as playwright:
            browser = playwright[BROWSER].launch()
            page = browser.new_page()
            page.set_content(
                "<style>main {background: linear-gradient(#fff, #eee)} div {position: absolute; top: 0; left: 0; width:"
                " 20px; height: 20px; background: #000}</style><main><p>Yard limit</p><div></div></main>"
            )
            js(page, "pixelCandidates([])")
            styled = page.evaluate("document.querySelectorAll('[style]').length")
            browser.close()
        self.assertEqual(styled, 0)

    def test_text_that_the_panel_shows_already_covered_is_reported(self):
        found = self.lines_for('<p>Departures</p><div class="cover"></div>')
        self.assertEqual(len(found), 1, found)
        self.assertIn('"Departures"', found[0])

    def test_text_in_a_see_through_panel_is_reported_after_the_panel_opens(self):
        html = self.HTML.replace(' role="group" hidden>', ' role="group">').replace(
            ".cover {{", "#size {{opacity: 0; pointer-events: none}} .cover {{"
        )
        html = html.replace(
            "size.hidden = false", "size.style.cssText = 'opacity: 1; pointer-events: auto'; more.hidden = false"
        )
        inside = '<p>Departures</p><div class="cover"></div><button id="more" data-control="more" hidden>More</button>'
        lines = self.lines_for(inside, html)
        found = [line for line in lines if "after open-size" in line]
        self.assertEqual(len(found), 1, lines)
        self.assertIn('"Departures"', found[0])


class TextInABoxOverAPicture(unittest.TestCase):
    """A page with a gradient background and one element on top of the gradient."""

    def lines_for(self, css, content, *options):
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>body {margin: 0; font: 16px'
            " sans-serif} .board {position: relative; height: 200px; color: #fff; background: linear-gradient(#203040,"
            f' #283850)}} {css}</style></head><body><main><h1>T</h1><div class="board">{content}</div></main></body></html>'
        )
        settings = ("--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast,clipped")
        lines = run_tool(html, *settings, *options)
        return of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")

    def test_faint_text_that_leaves_a_box_with_hidden_overflow_is_flagged(self):
        css = ".box {height: 20px; overflow: hidden} .out {position: %s; top: 120px; color: #24344a}"
        for position in ("absolute", "fixed"):
            with self.subTest(position=position):
                found = self.lines_for(css % position, '<div class="box"><p class="out">Departures</p></div>')
                self.assertEqual(len(found), 1, found)
                self.assertIn('p.out "Departures"', found[0])

    def test_text_under_a_transparent_shape_is_measured(self):
        css = "svg {position: absolute; inset: 0}"
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                shapes = (
                    f'<text x="10" y="40" fill="{color}">Main line</text><path d="M0 0h200v60H0z" fill="transparent"/>'
                )
                found = self.lines_for(css, f'<svg width="200" height="60">{shapes}</svg>')
                self.assertEqual(len(found), count, found)

    def test_a_label_inside_an_outline_is_measured(self):
        outline = '<rect width="200" height="60" fill="transparent" stroke="#fff"/>'
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                label = f'<text x="10" y="40" fill="{color}">Main line</text>'
                found = self.lines_for("", f'<svg width="200" height="60">{label}{outline}</svg>')
                self.assertEqual(len(found), count, found)

    def test_a_marker_over_a_drawn_label_is_not_taken_for_its_background(self):
        # Labels on a track diagram often ignore the pointer. If a person clicks such a label, the click goes to the
        # track under the label.
        for color, count in (("#fff", 0), ("#24344a", 1)):
            for css in ("", "text {pointer-events: none}"):
                with self.subTest(color=color, css=css):
                    label = f'<text x="10" y="40" font-size="22" fill="{color}">Main line track two</text>'
                    drawing = (
                        '<svg width="300" height="100"><rect width="300" height="100" fill="#203040"/>'
                        f'{label}<circle cx="105" cy="33" r="9" fill="#fff"/></svg>'
                    )
                    found = self.lines_for(css, drawing)
                    self.assertEqual(len(found), count, found)

    def test_a_colon_in_a_span_of_its_own_is_not_called_covered(self):
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                clock = f'<p style="margin: 0; font-size: 14px">12<span style="color: {color}">:</span>30</p>'
                found = self.lines_for("", clock)
                self.assertEqual(len(found), count, found)
                self.assertEqual([line for line in found if "under something" in line], [])

    def test_text_crossed_by_a_border_is_measured_beside_the_border(self):
        css = (
            "p {width: 200px; margin: 0; line-height: 20px} i {position: absolute; top: 0; left: 0; width: 30px;"
            " height: 7px; border-bottom: 6px solid #fff}"
        )
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                found = self.lines_for(css, f'<p style="color: {color}">Yard limit</p><i></i>')
                self.assertEqual(len(found), count, found)

    def test_text_inside_an_empty_frame_is_measured(self):
        css = "p {margin: 0; padding: 30px 20px} i {position: absolute; top: 0; left: 0; width: 300px; height: 90px; border: 4px solid #fff}"
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                found = self.lines_for(css, f'<p style="color: {color}">Yard limit</p><i></i>')
                self.assertEqual(len(found), count, found)
                self.assertEqual([line for line in found if "(needs" not in line], [])

    def test_turned_text_is_measured(self):
        css = "img, span {position: absolute; inset: 0} span {inset: 60px; width: 100px; height: 24px; rotate: -3deg}"
        image = f'<img alt="" src="data:image/svg+xml,{quote(DARK_PICTURE)}">'
        for color, count in (("#fff", 0), ("#24344a", 1)):
            caption = f'{image}<span style="color: {color}">Yard limit</span>'
            label = f'<text x="60" y="60" transform="rotate(10 60 60)" fill="{color}">Yard limit</text>'
            drawing = f'<svg width="300" height="200"><rect width="300" height="200" fill="#203040"/>{label}</svg>'
            for content in (caption, drawing):
                with self.subTest(color=color, content=content):
                    found = self.lines_for(css, content)
                    self.assertEqual(len(found), count, found)
                    self.assertEqual([line for line in found if "(needs" not in line], [])

    def test_readable_text_with_a_badge_over_its_corner_passes(self):
        css = (
            ".number {position: absolute; left: 20px; top: 20px; font-size: 18px; line-height: 20px}"
            " i {position: absolute; right: -8px; bottom: -8px; width: 16px; height: 16px; background: #fff}"
        )
        self.assertEqual(self.lines_for(css, '<div class="number">12<i></i></div>'), [])

    def test_a_caption_that_ignores_the_pointer_is_measured(self):
        css = "img, span {{position: absolute; inset: 0}} span {{pointer-events: none; color: {color}}}"
        content = f'<img alt="" src="data:image/svg+xml,{quote(DARK_PICTURE)}"><span>Yard limit</span>'
        self.assertEqual(self.lines_for(css.format(color="#fff"), content), [])
        found = self.lines_for(css.format(color="#24344a"), content)
        self.assertEqual(len(found), 1, found)
        self.assertIn('needs 4.5): span "Yard limit"', found[0])

    def test_a_picture_that_a_box_draws_behind_its_own_text_is_measured(self):
        # A negative `z-index` draws a child behind the words of its box. The browser still lists such a child before
        # the box.
        css = (
            ".hero {{isolation: isolate; position: relative; width: 200px; height: 40px; color: {color}}} .back,"
            " .hero > img {{position: absolute; inset: 0; z-index: -1}} img {{width: 200px; height: 40px}}"
        )
        picture = f'<img alt="" src="data:image/svg+xml,{quote(DARK_PICTURE)}">'
        for back in (picture, f'<div class="back">{picture}</div>'):
            content = f'<div class="hero">Yard limit{back}</div>'
            with self.subTest(content=content[:40] + back[:20]):
                self.assertEqual(self.lines_for(css.format(color="#fff"), content), [])
                found = self.lines_for(css.format(color="#24344a"), content)
                self.assertEqual(len(found), 1, found)
                self.assertIn('needs 4.5): div.hero "Yard limit"', found[0])

    def test_a_solid_tip_that_ignores_the_pointer_is_not_taken_for_the_background(self):
        css = "p {margin: 0} .tip {position: absolute; top: 0; left: 0; width: 40px; height: 20px; background: #fff;"
        css += " pointer-events: none}"
        self.assertEqual(self.lines_for(css, '<p>Yard limit</p><div class="tip"></div>'), [])

    def test_a_see_through_layer_that_ignores_the_pointer_does_not_hide_faint_text(self):
        # A page can lay a grain or a shade over a whole panel. The text under the layer is still there to read.
        css = "p {color: #24344a} .grain {position: absolute; inset: 0; pointer-events: none; "
        css += "background-image: linear-gradient(#ffffff10, #ffffff10)}"
        found = self.lines_for(css, '<p>Departures</p><div class="grain"></div>')
        self.assertEqual(len(found), 1, found)
        self.assertIn('needs 4.5): p "Departures"', found[0])

    def test_text_that_leaves_a_box_with_hidden_overflow_is_checked_against_the_window_edge(self):
        # The box does not cut off an absolute child, because the box itself has no `position`.
        content = '<div style="height: 20px; overflow: hidden"><p style="position: absolute; top: 120px; right: 2px; '
        content += 'margin: 0">Yard</p></div>'
        html = (
            f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main>{content}'
        )
        html += "</main></body></html>"
        lines = run_tool(html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "edge")
        self.assertTrue(any('p "Yard"' in line for line in of_check(lines, "edge")), lines)

    def test_a_button_that_turns_faint_under_the_edge_of_its_menu_is_flagged(self):
        css = """button {border: 0; color: #fff; background: linear-gradient(#203040, #283850)}
#open {position: absolute; top: 0; left: 0; width: 200px; height: 44px} #open[aria-expanded=true] {color: #24344a}
#menu {position: absolute; top: 0; left: 150px; background: #fff}"""
        content = """<button id="open" data-control="open" aria-expanded="false" onclick="menu.hidden = false;
this.setAttribute('aria-expanded', true)">Size of the letters</button><div id="menu" role="group" hidden>
<button data-control="larger">Larger</button></div>"""
        found = self.lines_for(css, content, "--simulated")
        self.assertEqual(len(found), 1, found)
        self.assertIn('needs 4.5): #open "Size of the letters"', found[0])

    def test_a_thick_line_drawn_over_part_of_a_text_is_not_taken_for_the_background(self):
        # The box that the browser gives for a drawn line does not include the width of the line.
        # The drawing is tall enough for the whole line. WebKit (https://webkit.org/) does not name a line at a point
        # outside an absolute drawing.
        css = "p, svg {position: absolute; left: 0; margin: 0} p {top: 40px} svg {top: 28px}"
        line = '<svg width="90" height="40"><path d="M0 8h90" stroke="#fff" stroke-width="16"/></svg>'
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                found = self.lines_for(css, f'<p style="color: {color}">Yard limit</p>{line}')
                self.assertEqual(len(found), count, found)

    def test_a_static_box_with_a_negative_z_index_still_covers_the_text(self):
        # `z-index` does nothing on a static box that is not in a flex or grid box.
        cover = "z-index: -1; display: inline-block; width: 80px; height: 20px; margin-left: -80px; background: #fff"
        found = self.lines_for("p {margin: 0}", f'<p>Yard limit<b style="{cover}"></b></p>')
        self.assertEqual([line for line in found if "(needs" in line], [])

    def test_a_solid_box_that_is_faded_with_the_box_around_it_is_not_taken_for_a_cover(self):
        css = "p {margin: 0; color: #24344a} .faded {position: absolute; top: 0; left: 0; opacity: .1}"
        css += " .tip {width: 200px; height: 40px; pointer-events: none; background: #fff}"
        found = self.lines_for(css, '<p>Yard limit</p><div class="faded"><div class="tip"></div></div>')
        self.assertEqual(len(found), 1, found)
        self.assertIn("(needs 4.5)", found[0])

    def test_a_see_through_box_around_the_text_and_its_solid_tip_does_not_uncover_the_text(self):
        css = "p {margin: 0} .dim {opacity: .6} .tip {position: absolute; top: 0; left: 0; width: 200px; height: 40px;"
        css += " pointer-events: none; background: #fff}"
        found = self.lines_for(css, '<div class="dim"><p>Yard limit</p><div class="tip"></div></div>')
        self.assertEqual([line for line in found if "(needs" in line], [])

    def test_a_part_that_is_drawn_away_from_its_element_covers_the_text_that_it_lies_on(self):
        part = "content: ''; background: #fff; width: 60px"
        pages = {
            "placed from a box around the element": (
                f".host::after {{{part}; height: 20px; position: absolute; top: 40px; left: 0}} .host {{display: inline-block}}",
                (
                    '<p style="top: 40px">Yard</p><div style="position: relative; padding: 90px 0 0 300px">'
                    '<span class="host">x</span></div>'
                ),
            ),
            "standing high above its line": (
                f".host::before {{{part}; height: 90px; display: inline-block}}",
                '<p style="top: 100px">Yard</p><div style="position: absolute; top: 80px"><span class="host">x</span></div>',
            ),
        }
        for name, (css, content) in pages.items():
            with self.subTest(name):
                found = self.lines_for("p {position: absolute; left: 0; margin: 0} " + css, content)
                self.assertEqual([line for line in found if "(needs" in line], [])

    def test_a_part_that_a_rare_style_moves_covers_the_text_that_it_lies_on(self):
        block = "content: ''; background: #fff; width: 60px; height: 20px"
        over = f".host::after {{{block}; position: absolute; top: 40px; left: 0}}"
        held = '<div class="box"><span class="host">x</span></div>'
        pages = {
            "a negative indent": (
                ".host::before {content: 'MMMMMMMM'; background: #fff} .host {display: block; text-indent: -300px}",
                (
                    '<p style="top: 0">Yard</p><div style="position: absolute; top: 0; left: 300px; width: 200px">'
                    '<span class="host">x</span></div>'
                ),
            ),
            "a vertical-align length": (
                f".host::before {{{block}; display: inline-block; vertical-align: 100px}}",
                '<p style="top: 0">Yard</p><div style="position: absolute; top: 0"><span class="host">x</span></div>',
            ),
            "a grid area": (
                (
                    ".box {display: grid; grid-template: 90px 90px / 300px; position: relative} "
                    f".box::after {{{block}; position: absolute; top: 0; left: 0; grid-area: 2 / 1}}"
                ),
                '<p style="top: 90px">Yard</p><div class="box"></div>',
            ),
            "a zoomed element": (over + " .host {zoom: 2}", '<p style="top: 80px">Yard</p>' + held),
            "a right-to-left box around the part": (
                f".box {{direction: rtl; position: relative; width: 400px}} {over} .host::after {{right: 0}}",
                '<p style="top: 40px; left: 340px">Yard</p>' + held,
            ),
            "a negative indent in calc": (
                ".host::before {content: 'MMMMMMMM'; background: #fff} .host {display: block; text-indent: calc(0% - 300px)}",
                (
                    '<p style="top: 0">Yard</p><div style="position: absolute; top: 0; left: 300px; width: 200px">'
                    '<span class="host">x</span></div>'
                ),
            ),
            "a box written from top to bottom": (
                f".box {{writing-mode: vertical-rl; position: relative; width: 400px; height: 100px}} {over} .host::after {{right: 0}}",
                ('<p style="top: 40px; left: 340px">Yard</p>' + held),
            ),
        }
        for name, (css, content) in pages.items():
            with self.subTest(name):
                found = self.lines_for("p {position: absolute; left: 0; margin: 0} " + css, content)
                self.assertEqual([line for line in found if "(needs" in line], [])
                # The tool saw that the part covers the word, so the tool did not measure the word.
                self.assertTrue(any('p "Yard"' in line and "not measured" in line for line in found), found)

    def test_a_part_on_a_right_to_left_page_covers_the_text_that_it_lies_on(self):
        css = ".board {position: static} html {direction: rtl} p {position: absolute; left: 0; top: 40px; margin: 0} "
        css += ".host::after {content: ''; background: #fff; width: 60px; height: 20px; position: absolute; top: 40px;"
        css += " left: 0; right: 0}"
        found = self.lines_for(css, '<p style="left: auto; right: 0">Yard</p><span class="host">x</span>')
        self.assertEqual([line for line in found if "(needs" in line], [])
        self.assertTrue(any('p "Yard"' in line and "not measured" in line for line in found), found)

    def test_a_solid_gradient_tip_that_ignores_the_pointer_is_not_taken_for_the_background(self):
        css = (
            "p {margin: 0} .tip {position: absolute; top: 0; left: 0; width: 40px; height: 20px; pointer-events: none; "
        )
        css += "background-image: linear-gradient(#fff, #fff)}"
        self.assertEqual(self.lines_for(css, '<p>Yard limit</p><div class="tip"></div>'), [])

    def test_a_layer_whose_solid_gradient_does_not_fill_it_does_not_hide_faint_text(self):
        # A page draws a rule line, or colors the letters of a heading, with a gradient.
        layers = {
            "a line along one edge": "background: linear-gradient(#fff, #fff) 0 100% / 100% 2px no-repeat",
            "a color for letters only": "background-image: linear-gradient(#fff, #fff); background-clip: text",
        }
        for name, layer in layers.items():
            with self.subTest(name):
                css = f"p {{color: #24344a}} .rule {{position: absolute; inset: 0; pointer-events: none; {layer}}}"
                found = self.lines_for(css, '<p>Departures</p><div class="rule"></div>')
                self.assertEqual(len([line for line in found if "(needs 4.5)" in line]), 1, found)


class TextUnderABar(unittest.TestCase):
    """Checks a page with a long list and a bar that stays at the bottom of the window. On a phone held sideways, a
    person has to scroll to see the whole list."""

    def lines_for(self, checks, ink="#000", bar=""):
        # If a page has a gradient behind its text, the tool takes a picture of the page. The tool then measures the
        # contrast of each row in that picture.
        rows = "".join(f"<span>Row {number}</span>" for number in range(1, 17))
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>body {margin: 0; font: 18px'
            f" sans-serif; background: linear-gradient(#fff, #fff); color: {ink}}} span {{display: block; height: 20px;"
            " margin-bottom: 6px} nav {position: sticky; bottom: 0; height: 60px; background: #ddd; color: #000;"
            f' {bar}}}</style></head><body><main><h1>T</h1>{rows}</main><nav><a href="#x">Home</a></nav></body></html>'
        )
        return run_tool(html, "--widths", "844x390", "--themes", "light", "--looks", "a", "--checks", checks)

    def test_a_row_that_scrolls_out_from_under_the_bar_is_not_reported(self):
        lines = self.lines_for("pixel-contrast,fixed-covers")
        found = of_check(lines, "pixel-contrast") + of_check(lines, "fixed-covers") + of_check(lines, "cut-short")
        self.assertEqual(found, [], lines)

    def test_a_faint_row_that_is_out_of_sight_at_first_is_reported(self):
        found = of_check(self.lines_for("pixel-contrast", ink="#bbb"), "pixel-contrast")
        # When the page opens, the bar covers Row 11. A person has to scroll down to see Row 16.
        for row in ('span "Row 11"', 'span "Row 16"'):
            self.assertTrue(any(row in line for line in found), found)

    def test_a_row_that_the_bar_covers_at_the_end_of_the_page_is_reported(self):
        # The negative margin pulls the bar up over the last rows. If a person scrolls to the end of the page, the bar
        # still covers those rows.
        found = of_check(self.lines_for("fixed-covers", bar="margin-top: -60px"), "fixed-covers")
        self.assertTrue(any('nav covers span "Row 16"' in line for line in found), found)


class LinesSetCloseTogether(unittest.TestCase):
    """A heading with two lines of text. The boxes around the lines overlap, and every letter can still be seen."""

    def lines_for(self, color):
        html = f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
h1 {{margin: 0; padding: 20px; font: 40px/1 sans-serif; color: #fff; background: linear-gradient(#203040, #283850)}}
</style></head>
<body><main><h1><span style="color: {color}">Main line</span><br><em>Yard limit</em></h1></main></body></html>"""
        return found_in(html)

    def test_readable_lines_pass(self):
        self.assertEqual(self.lines_for("#fff"), [])

    def test_a_faint_line_is_flagged(self):
        found = self.lines_for("#24344a")
        self.assertEqual(len(found), 1, found)
        self.assertIn('needs 3.0): span "Main line"', found[0])

    def test_a_line_above_a_highlighted_line_is_measured(self):
        html = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
h1 {margin: 0; padding: 20px; font: 40px/1 sans-serif; color: #fff; background: linear-gradient(#203040, #283850)}
mark {color: #000; background: #fff}</style></head><body><main><h1>Main line<br><mark>Yard limit</mark></h1></main></body></html>"""
        self.assertEqual(found_in(html), [])

    def test_lines_in_a_drawing_are_measured(self):
        for color, count in (("#fff", 0), ("#24344a", 1)):
            with self.subTest(color=color):
                found = found_in(
                    '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1>'
                    '<svg width="300" height="100"><rect width="300" height="100" fill="#203040"/><g font-size="22">'
                    f'<text x="10" y="40" fill="{color}">Main line</text><text x="10" y="60" fill="#fff">Yard limit</text>'
                    "</g></svg></main></body></html>"
                )
                self.assertEqual(len(found), count, found)
                self.assertEqual([line for line in found if "(needs" not in line], [])


class SameWordsOnTwoBackgrounds(unittest.TestCase):
    def test_each_copy_of_the_same_words_is_measured(self):
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .a {padding: 8px; background: linear-gradient(#203040, #283850)}"
            " .b {padding: 8px; background: linear-gradient(#fff, #f4f4f4)} .t {color: #fff}</style></head>"
            '<body><main><h1>T</h1><div class="a"><span class="t">Due</span></div>'
            '<div class="b"><span class="t">Due</span></div></main></body></html>'
        )
        self.assertTrue(any('"Due"' in line for line in pixel_lines(html)), pixel_lines(html))


class TextFields(unittest.TestCase):
    """axe cannot judge a field over a background image. A field shows its value. An empty field shows its placeholder."""

    def test_an_empty_field_with_no_placeholder_has_nothing_to_measure(self):
        self.assertEqual(pixel_lines(FIELD_PAGE.format(hint="#222", attrs="")), [])

    def test_a_readable_placeholder_passes(self):
        self.assertEqual(pixel_lines(FIELD_PAGE.format(hint="#444", attrs='placeholder="50"')), [])

    def test_a_faint_placeholder_is_flagged(self):
        lines = pixel_lines(FIELD_PAGE.format(hint="#c8c2b0", attrs='placeholder="50"'))
        self.assertTrue(lines and "#len" in lines[0] and "placeholder" in lines[0], lines)

    def test_a_readable_value_passes(self):
        self.assertEqual(pixel_lines(FIELD_PAGE.format(hint="#c8c2b0", attrs='value="50"')), [])


class LongPage(unittest.TestCase):
    def test_the_page_scrolls_about_once_for_each_window_of_text(self):
        rows = "".join(f"<p>Car {n}</p>" for n in range(400))
        style = "p {margin: 0; height: 20px} main {background: linear-gradient(#fff, #eee)}"
        with sync_playwright() as playwright:
            browser = playwright[BROWSER].launch()
            page = browser.new_page(viewport={"width": 1280, "height": 800})
            page.set_content(f"<style>{style}</style><main>{rows}</main>")
            page.evaluate(
                "window.moves = 0; for (const name of ['scrollTo', 'scrollBy']) { const move = window[name].bind(window);"
                " window[name] = (...to) => { window.moves += 1; move(...to); }; }"
            )
            found = js(page, "pixelCandidates([])")
            moves, top = page.evaluate("[window.moves, window.scrollY]")
            browser.close()
        self.assertEqual(len(found["candidates"]), 400)
        self.assertLess(moves, 30)  # the page is 10 windows tall
        self.assertEqual(top, 0)

    def test_a_long_list_that_nothing_covers_is_measured_without_probing_it(self):
        # Asking the browser what lies at a point takes longer as a page grows. A grain over the whole list ignores the
        # pointer, so the browser never names the grain. A bullet on each row and a pin beside the list cover no text.
        rows = "".join(f"<p>Box car {n} waits in the yard</p>" for n in range(1000))
        style = "p {margin: 0} main {position: relative; background: linear-gradient(#fff, #eee)} .grain {position:"
        style += " absolute; inset: 0; pointer-events: none; background-image: linear-gradient(#0001, #0001)}"
        style += (
            " p::before, .pin::before {content: ''; display: inline-block; width: 5px; height: 5px; background: #000}"
        )
        style += " .pin::before {position: absolute; top: 0; right: 0}"
        with sync_playwright() as playwright:
            browser = playwright[BROWSER].launch()
            page = browser.new_page(viewport={"width": 1280, "height": 800})
            page.set_content(f'<style>{style}</style><main>{rows}<div class="grain"></div></main><i class="pin"></i>')
            page.evaluate(
                "window.asked = 0; for (const name of ['elementFromPoint', 'elementsFromPoint']) {"
                " const ask = document[name].bind(document);"
                " document[name] = (x, y) => { window.asked += 1; return ask(x, y); }; } 0"
            )
            found = js(page, "pixelCandidates([])")
            asked = page.evaluate("window.asked")
            browser.close()
        self.assertEqual(len(found["candidates"]), 1000)
        self.assertEqual(asked, 0)


class StickyHeadings(unittest.TestCase):
    def test_a_readable_heading_far_down_the_page_is_not_flagged(self):
        rows = "<p>Car</p>" * 60
        html = f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {{margin: 0; font: 16px sans-serif; background: linear-gradient(#fff, #eee)}} p {{margin: 0; height: 20px}}
h2 {{position: sticky; top: 0; margin: 0; color: #fff; background: linear-gradient(#203040, #283850)}}</style></head>
<body><main><h1>T</h1><section><h2>One</h2>{rows}</section><section><h2>Two</h2>{rows}</section></main></body></html>"""
        self.assertEqual(pixel_lines(html), [])


def edge_lines(html):
    """The field-edge problem lines the tool prints for a page."""
    lines = run_tool(
        html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "field-edge", "--jobs", "1"
    )
    return of_check(lines, "field-edge")


def field_with_border(border, background):
    return (
        FIELD_PAGE.format(hint="#444", attrs="")
        .replace("1px solid #333", "1px solid " + border)
        .replace("repeating-linear-gradient(0deg, #f4efe0 0 10px, #ece6d4 10px 20px)", background)
    )


PAPER = "repeating-linear-gradient(0deg, #f4efe0 0 10px, #ece6d4 10px 20px)"


class FieldEdges(unittest.TestCase):
    """A person must be able to see where an empty field is.

    The border or the fill needs 3:1 contrast with what is around the field
    (WCAG 1.4.11).
    """

    def test_a_dark_border_on_paper_passes(self):
        self.assertEqual(edge_lines(field_with_border("#333", PAPER)), [])

    def test_a_faint_border_on_paper_is_flagged(self):
        lines = edge_lines(field_with_border("#d8d2c0", PAPER))
        self.assertTrue(lines and "#len" in lines[0] and "background image" in lines[0], lines)

    def test_a_faint_border_on_a_solid_color_is_flagged(self):
        lines = edge_lines(field_with_border("#ddd", "#fff"))
        self.assertTrue(lines and "#len" in lines[0] and "needs 3" in lines[0], lines)

    def test_a_grey_border_on_a_solid_color_passes(self):
        self.assertEqual(edge_lines(field_with_border("#767676", "#fff")), [])

    def test_a_field_with_no_border_or_fill_is_flagged(self):
        lines = edge_lines(field_with_border("transparent", "#fff").replace("1px solid transparent", "0"))
        self.assertTrue(lines and "no border or fill" in lines[0], lines)


FIXTURE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>f</title><style>
body { margin: 0; font: 18px sans-serif }
.band { padding: 12px; margin: 8px 0; color: #fff }
.image { background: repeating-linear-gradient(0deg, #202840 0 10px, #283050 10px 20px) }
.gradient { background: linear-gradient(90deg, #402020, #e0e0ff); color: #202020 }
.solid { background: #204020 }
.spacer { height: 1500px }
#bar { position: fixed; left: 0; right: 0; top: 0; height: 36px; padding: 4px 12px; box-sizing: border-box;
  background: repeating-linear-gradient(90deg, #303a50 0 8px, #384260 8px 16px); color: #fff }
</style></head><body><div id="bar">Pinned bar text</div><main><h1>F</h1>
<div class="band image">Image band text <b style="color:#283050">same as the image</b></div>
<div class="band solid">Solid band text</div>
<div class="band image"><svg width="260" height="40"><rect x="2" y="4" width="200" height="30" fill="#fbf7e8" stroke="#7b2d8e"/>
<text x="100" y="26" text-anchor="middle" fill="#7b2d8e" font-size="16">Drawn text</text></svg></div>
<div class="spacer"></div>
<div class="band gradient">Gradient band below the fold</div>

<div class="spacer"></div><div class="band image">Image band at the very bottom</div></main></body></html>"""


def one_by_one(page, candidates):
    """The slow way: a picture of each rectangle by itself, measured with the same arithmetic."""
    scratch = page.context.new_page()
    try:
        out = []
        for item in candidates:
            if not item["pinned"]:
                js(page, "setBarsVisible(false)")
            pieces = []
            for x, y, w, h in item["rects"]:
                clip = {
                    "x": math.floor(x) - 1,
                    "y": math.floor(y) - 1,
                    "width": math.ceil(w) + 3,
                    "height": math.ceil(h) + 3,
                }
                clip["x"], clip["y"] = max(clip["x"], 0), max(clip["y"], 0)
                style = page.add_style_tag(content=pixel.HIDE_ALL_TEXT)
                png = page.screenshot(clip=clip, full_page=not item["pinned"], animations="disabled")
                style.evaluate("e => e.remove()")
                pieces.append((png, [x - clip["x"], y - clip["y"], w, h]))
            if not item["pinned"]:
                js(page, "setBarsVisible(true)")
            ratios = [
                pixel.ratios_from(scratch, [(png, 0)], [{"rects": [rect], "color": item["color"]}])[0]
                for png, rect in pieces
            ]
            seen = [ratio for ratio in ratios if ratio is not None]
            out.append(min(seen) if seen else None)
        return out
    finally:
        scratch.close()


PLATE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>p</title><style>
body { margin: 0; font: 18px sans-serif }
.sheet { width: 400px; padding: 14px; background: repeating-linear-gradient(0deg, #f1eace 0 22px, #e4dfc0 22px 23px); color: #1f2a3a }
.under { color: #111; text-decoration: underline; text-decoration-color: #111 }
.plate { display: inline-block; padding: 2px 10px; color: #fff; border: 2px solid #2e120d; border-radius: 3px;
  background: linear-gradient(#7a3328, #5a241c); box-shadow: inset 0 2px 3px rgba(255, 255, 255, .3), inset 0 -2px 3px rgba(0, 0, 0, .4) }
</style></head><body><main><h1>P</h1><div class="sheet"><span class="plate">SP 33501</span> Boxcar</div>
<div class="sheet"><span class="under">Storage bin 1 Case A1 with an underline</span></div></main></body></html>"""


class WindowSizedLayout(unittest.TestCase):
    """When a style places text by the height of the window, the text is measured where it was drawn."""

    PAGE = """<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>
body {margin: 0; font: 18px sans-serif; background: #fff}
.plate {position: absolute; left: 10px; width: 200px; height: 40px; background: #203050; color: #fff}
.plate.low {top: 60vh}
.tall {height: 3000px}
</style></head><body><main><h1>T</h1><div class="plate low">Plate</div><div class="tall"></div></main></body></html>"""

    def test_text_placed_by_window_height_is_judged_against_its_own_plate(self):
        self.assertEqual(pixel_lines(self.PAGE), [])


class PlateText(unittest.TestCase):
    def test_white_text_on_a_bordered_shaded_plate_passes(self):
        """Contrast is measured against the surface directly behind the text.

        Neither an underline nor a colored plate beside the text affects the result.
        """
        self.assertEqual(pixel_lines(PLATE), [])


FORCED = """<!doctype html><html lang="en" {root}><head><meta charset="utf-8"><title>f</title><style>
body {{ margin: 0; font: 18px sans-serif }}
.plate {{ margin: 12px; padding: 12px; background: repeating-linear-gradient(0deg, #202840 0 10px, #283050 10px 20px) }}
{rule}
</style></head><body><main><h1>F</h1><div class="plate"><span class="tag">Road number 12730</span></div></main></body></html>"""


class ThemesThatForceColors(unittest.TestCase):
    def test_a_theme_rule_forcing_color_and_text_fill_with_important_does_not_stop_text_being_hidden(self):
        """A theme rule that forces the color and text fill with !important is more specific than a hiding style sheet; the letters must still go."""
        html = FORCED.format(
            root='data-theme="dark"',
            rule='html[data-theme="dark"] .plate .tag {color: #eee !important; -webkit-text-fill-color: #eee !important}',
        )
        self.assertEqual(pixel_lines(html), [])


class FastPathMatchesSlowPath(unittest.TestCase):
    def test_every_candidate_gets_the_same_ratio_either_way(self):
        """One picture of the whole page, cut up, must agree with a picture of each rectangle alone."""
        with sync_playwright() as playwright:
            browser = playwright[BROWSER].launch()
            page = browser.new_context(viewport={"width": 800, "height": 600}).new_page()
            page.set_content(FIXTURE)
            found = js(page, "pixelCandidates(['svg text'])")
            labels = [c["label"] for c in found["candidates"]]
            self.assertFalse(any("Solid band" in label for label in labels), "solid backgrounds are axe's job")
            self.assertTrue(any("below the fold" in label for label in labels), "text below the fold is measured")
            self.assertTrue(any(c["pinned"] for c in found["candidates"]), "text in a pinned bar is measured")
            self.assertTrue(
                any(c["ratio"] is not None for c in found["candidates"]), "drawn text is judged by its shape"
            )
            fast = pixel.measure_candidates(page, found["candidates"])
            slow = one_by_one(page, found["candidates"])
            browser.close()
        for label, a, b in zip(labels, fast, slow, strict=True):
            self.assertAlmostEqual(a, b, delta=0.05, msg=label)
        self.assertLess(min(fast), 1.2, "the text in the color of the image is found")


if __name__ == "__main__":
    unittest.main()
