"""Fixture tests for the source checks. They need node and `npm ci --prefix tools/screen-check/lint`, and are
skipped without them.

The source checks are html-validate (https://html-validate.org/) and stylelint (https://stylelint.io/).

    python -m unittest discover tools/screen-check/tests
"""

import unittest

from run_tool import check_of, run_tool
from screencheck import sourcelint

PAGE = '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>t</title><style>%s</style></head><body><main><h1>T</h1>%s</main></body></html>'
OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1")
READY = sourcelint.LINT.joinpath("node_modules", ".bin", "stylelint").exists()


def lines(css, body, check):
    """The findings of `check` (printed as <check>:<rule>) for a small page."""
    printed = run_tool(PAGE % (css, body), *OPTIONS, "--checks", check)
    return [line for line in printed if check_of(line) and check_of(line).startswith(check + ":")]


@unittest.skipUnless(READY, "run npm ci --prefix tools/screen-check/lint first")
class SourceChecks(unittest.TestCase):
    def test_a_duplicate_id_is_an_html_validate_finding(self):
        found = lines("", '<p id="a">x</p><p id="a">y</p>', "html-validate")
        self.assertTrue([line for line in found if "no-dup-id" in line])

    def test_clean_markup_has_none(self):
        self.assertEqual(lines("", "<p>Fine</p>", "html-validate"), [])

    def test_a_table_needs_a_caption(self):
        table = "<table>%s<tbody><tr><td>Boxcar</td></tr></tbody></table>"
        self.assertIn("must have <caption>", "\n".join(lines("", table % "", "html-validate")))
        self.assertEqual(lines("", table % "<caption>Cars in the yard</caption>", "html-validate"), [])

    def test_orphan_declarations_after_a_rule_are_a_css_syntax_error(self):
        css = ".a { color: var(--ink); }\n  background: red;\n}\n"
        found = lines(css, "<p>x</p>", "stylelint")
        self.assertTrue([line for line in found if "CssSyntaxError" in line])

    def test_a_raw_color_and_a_physical_property_are_flagged_and_tokens_pass(self):
        found = lines(".a { color: #123456; margin-left: 4px; }", "<p class=a>x</p>", "stylelint")
        text = "\n".join(found)
        self.assertIn("strict-value", text)
        self.assertIn("logical", text)
        self.assertEqual(
            lines(".a { color: var(--ink); margin-inline-start: 4px; }", "<p class=a>x</p>", "stylelint"), []
        )

    def test_a_general_override_after_a_specific_rule_is_allowed(self):
        css = ".card .name { color: var(--ink); }\n.name { color: var(--accent); }"
        self.assertEqual(lines(css, '<div class="card"><p class="name">x</p></div>', "stylelint"), [])

    def test_justified_text_is_flagged_and_a_centered_label_passes(self):
        justified = lines("p { text-align: justify; }", "<p>x</p>", "stylelint")
        self.assertIn("a11y/no-text-align-justify", "\n".join(justified))
        self.assertEqual(lines("button { text-align: center; }", "<p>x</p>", "stylelint"), [])


if __name__ == "__main__":
    unittest.main()
