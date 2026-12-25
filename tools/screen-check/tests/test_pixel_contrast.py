"""Regression tests for the pixel-contrast check, run against small pages.

    python -m unittest discover tools/screen-check/tests

They start a browser, so they need the tool's requirements installed.
"""

import math
import unittest
from pathlib import Path

from playwright.sync_api import sync_playwright
from run_tool import BROWSER, of_check, run_tool
from screencheck import pixel
from screencheck.session import js

CHECK = Path(__file__).resolve().parent.parent / "check.py"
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


class TextUnderAnOverlay(unittest.TestCase):
    def test_text_under_a_link_stretched_over_its_card_is_said_to_be_unmeasured(self):
        html = (
            '<!doctype html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>'
            "body {margin: 0; font: 16px sans-serif} .card {position: relative; padding: 12px; color: #2a3a50;"
            " background: linear-gradient(#203040, #283850)} .card a {position: absolute; inset: 0}</style></head>"
            '<body><main><h1>T</h1><div class="card"><span>Faint words</span><a href="#x" aria-label="Open"></a></div>'
            "</main></body></html>"
        )
        lines = run_tool(html, "--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast")
        found = of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")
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
        # The tool opens panels only if it runs a layout check. `clipped` is a layout check.
        options = ("--widths", "1280", "--themes", "light", "--looks", "a", "--checks", "pixel-contrast,clipped")
        lines = run_tool((html or self.HTML).format(inside=inside), *options, "--simulated")
        return of_check(lines, "pixel-contrast") + of_check(lines, "cut-short")

    def test_text_that_was_on_the_page_before_the_panel_covered_it_passes(self):
        self.assertEqual(self.lines_for(""), [])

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
