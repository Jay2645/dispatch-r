"""Fixture tests for the [lighthouse] check. Needs `npm ci --prefix tools/screen-check/lint`.

The check runs the mobile audits of Lighthouse (https://github.com/GoogleChrome/lighthouse).

python -m unittest discover tools/screen-check/tests
"""

import unittest

from run_tool import check_of, needs, run_tool
from screencheck.lighthouse import AUDITS, failures
from screencheck.sourcelint import BIN

PAGE = '<!doctype html><html lang="en"><head><meta charset="utf-8">%s<title>t</title></head><body><main><h1>T</h1>%s</main></body></html>'
PHONE_VIEWPORT = '<meta name="viewport" content="width=device-width, initial-scale=1">'
NO_PASTE = (
    '<label>Road <input id="road"></label><script>road.addEventListener("paste", (e) => e.preventDefault())</script>'
)
OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1", "--checks", "lighthouse")


def audits(head, body):
    """The Lighthouse audits that failed on the page."""
    return {check_of(line).split(":", 1)[1] for line in run_tool(PAGE % (head, body), *OPTIONS) if check_of(line)}


class AuditsThatCouldNotRun(unittest.TestCase):
    """An audit Lighthouse could not run must be reported, not read as a pass."""

    def report(self, broken):
        audits = {audit_id: {"score": 1, "scoreDisplayMode": "binary", "title": audit_id} for audit_id in AUDITS}
        audits[broken] = {"score": None, "scoreDisplayMode": "error", "errorMessage": "trace was empty"}
        return {"audits": audits}

    def test_an_audit_in_error_is_a_tool_error(self):
        found = failures(self.report("dom-size-insight"))
        self.assertEqual(
            found, [("tool-error", "lighthouse could not run the dom-size-insight audit: trace was empty")]
        )

    def test_an_informative_audit_that_found_something_is_a_failure(self):
        report = self.report("dom-size-insight")
        report["audits"]["dom-size-insight"] = {"score": 1, "scoreDisplayMode": "binary", "title": "fine"}
        report["audits"]["non-composited-animations"] = {
            "score": None,
            "scoreDisplayMode": "informative",
            "title": "Avoid non-composited animations",
            "details": {"items": [{"node": {"selector": "div.grow"}}]},
        }
        self.assertEqual(
            failures(report), [("lighthouse:non-composited-animations", "Avoid non-composited animations div.grow")]
        )

    def test_an_audit_missing_from_the_report_is_a_tool_error(self):
        report = self.report("dom-size-insight")
        del report["audits"]["deprecations"]
        self.assertIn("deprecations", " ".join(text for _, text in failures(report)))


@unittest.skipUnless((BIN / "lighthouse").exists(), "run npm ci --prefix tools/screen-check/lint first")
@needs("lighthouse")
class Lighthouse(unittest.TestCase):
    def test_a_page_with_no_phone_viewport_and_a_field_that_refuses_paste_fails_both_audits(self):
        self.assertEqual(audits("", NO_PASTE), {"viewport-insight", "paste-preventing-inputs"})

    def test_a_phone_viewport_and_a_plain_field_pass(self):
        self.assertEqual(audits(PHONE_VIEWPORT, '<label>Road <input id="road"></label>'), set())


if __name__ == "__main__":
    unittest.main()
