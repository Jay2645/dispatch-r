"""Tests for [too-new]. They need node and `npm ci --prefix tools/screen-check/lint`.

Baseline (https://web.dev/baseline) calls a feature widely available once every major browser has had it for 30
months. By that count, `:has()` became widely available in June 2026, and container query units did in August
2025. `field-sizing` and `closedby` are still too new.

    python -m unittest discover tools/screen-check/tests
"""

import unittest

from run_tool import of_check, run_pages

PAGE = """<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>t</title>{head}</head>
<body><main><h1>T</h1>{body}</main></body></html>"""
OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1", "--checks", "too-new")


def found_on(head="", body="", files=()):
    """The [too-new] problem lines for a small page."""
    return of_check(run_pages([("t.html", PAGE.format(head=head, body=body))], *OPTIONS, files=files), "too-new")


class TooNew(unittest.TestCase):
    def test_a_new_css_property_is_flagged_once_for_a_page_with_two_views(self):
        lines = found_on("<style>p { field-sizing: content }</style>", '<a href="#two">Two</a>')
        self.assertEqual(len(lines), 1, lines)
        self.assertIn("field-sizing", lines[0])

    def test_a_new_attribute_that_a_script_adds_is_flagged(self):
        script = "<script>document.querySelector('dialog').setAttribute('closedby', 'any')</script>"
        self.assertIn("closedby", "\n".join(found_on(body="<dialog>D</dialog>" + script)))

    def test_a_stylesheet_in_a_file_of_its_own_is_checked(self):
        sheet = ("page.css", "p { field-sizing: content }")
        lines = found_on('<link rel="stylesheet" href="page.css">', files=[sheet])
        self.assertIn("field-sizing", "\n".join(lines))

    def test_older_features_and_a_feature_behind_supports_pass(self):
        css = "h1:has(+ p) { width: 10cqw } @supports (field-sizing: content) { p { field-sizing: content } }"
        self.assertEqual(found_on(f"<style>{css}</style>", "<dialog>D</dialog>"), [])


if __name__ == "__main__":
    unittest.main()
