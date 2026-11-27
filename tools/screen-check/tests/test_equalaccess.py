"""Fixture tests for the [equal-access] check (IBM's engine). Needs `npm ci --prefix tools/screen-check/lint`.

python -m unittest discover tools/screen-check/tests
"""

import unittest

from run_tool import check_of, run_tool
from screencheck.equalaccess import ACE_SCRIPT

PAGE = '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>t</title></head><body><main><h1>T</h1>%s</main></body></html>'
OPTIONS = ("--widths", "412", "--themes", "light", "--looks", "a", "--jobs", "1", "--checks", "equal-access")


def found(body):
    return [line for line in run_tool(PAGE % body, *OPTIONS) if (check_of(line) or "").startswith("equal-access:")]


@unittest.skipUnless(ACE_SCRIPT.exists(), "run npm ci --prefix tools/screen-check/lint first")
class EqualAccess(unittest.TestCase):
    def test_an_image_without_alt_text_is_a_failure(self):
        self.assertTrue(found('<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=">'))

    def test_an_image_with_alt_text_and_a_labeled_field_pass(self):
        body = (
            '<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="Layout"><label>Name <input type="text"></label>'
        )
        self.assertEqual(found(body), [])


if __name__ == "__main__":
    unittest.main()
