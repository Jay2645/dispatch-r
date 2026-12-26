"""The report: problem lines print and parse by one definition, with no browser.

python -m unittest discover tools/screen-check/tests
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from screencheck.contract import union_ids, wanted_ids
from screencheck.report import Place, Report, parse_line
from screencheck.sizes import dims, is_phone, sort_key


def round_trip(places_and_problems):
    """Prints problems, writes them to a file, and reads them back into a new report."""
    report = Report([], [])
    for place, check, msg in places_and_problems:
        report.add(place, check, msg)
    with tempfile.TemporaryDirectory() as folder:
        saved = Path(folder) / "out.txt"
        saved.write_text("\n".join(report.lines()) + f"\n{len(report.lines())} problems\n", encoding="utf-8")
        return report, Report.from_output([saved])


class RoundTrip(unittest.TestCase):
    def test_a_note_in_saved_output_is_not_a_problem(self):
        with tempfile.TemporaryDirectory() as folder:
            saved = Path(folder) / "out.txt"
            saved.write_text("note: a.html #start in look a had a load time of 54 ms.\n0 problems\n", encoding="utf-8")
            self.assertEqual(Report.from_output([saved]).lines(), [])

    def check_same(self, place, msg):
        before, after = round_trip([(place, "clipped", msg)])
        self.assertEqual(after.lines(), before.lines())
        self.assertEqual(after.rows.keys(), before.rows.keys())

    def test_a_plain_view(self):
        self.check_same(Place("shell.html", "412", "dark", "real", "#engineer"), "text cut off: button 'Go'")

    def test_a_state_note(self):
        self.check_same(Place("shell.html", "412", "dark", "real", "#find", "state:empty"), "nothing shows")

    def test_a_message_with_line_breaks_stays_one_line(self):
        place = Place("shell.html", "412", "light", "real", "#start")
        before, after = round_trip([(place, "console", "uncaught exception: Error: boom\n    at foo (x.js:1)")])
        self.assertNotIn("\n", before.lines()[0])
        self.assertEqual(after.lines(), before.lines())

    def test_an_after_a_then_b_note_with_arrows_and_spaces_in_the_message(self):
        place = Place("inventory.html", "1280", "light", "friendly", "#start", "after unl > r56 > photos-56")
        self.check_same(place, 'x [brackets] and "quotes" and 12px, 3x4')

    def test_a_line_that_is_not_a_problem_line_fails_loudly(self):
        with self.assertRaises(ValueError):
            parse_line("shell.html 412px dark real #start [clipped] words with spaces only")


class Report_(unittest.TestCase):
    def test_a_skipped_check_is_not_recorded(self):
        report = Report([], ["clipped"])
        report.add(Place("p", "412", "light", "a", "#v"), "clipped", "x")
        self.assertEqual(report.lines(), [])

    def test_sizes_of_one_problem_are_listed_together(self):
        report = Report([], [])
        for size in ("1280", "412"):
            report.add(Place("p", size, "light", "a", "#v"), "edge", "same")
        self.assertEqual(len(report.lines()), 1)
        self.assertIn("412,1280px", report.lines()[0])


class Sizes(unittest.TestCase):
    def test_sizes(self):
        self.assertEqual(dims("412"), (412, 870))
        self.assertEqual(dims("844x390"), (844, 390))
        self.assertTrue(is_phone("844x390"))
        self.assertFalse(is_phone("1280"))
        self.assertEqual(sorted(["1280", "412", "844x390"], key=sort_key), ["412", "844x390", "1280"])


class Contract(unittest.TestCase):
    def test_a_control_restricted_to_one_look_is_wanted_only_there(self):
        entries = ["a", {"id": "b", "looks": ["real"], "reason": "only the real look has it"}]
        self.assertEqual(wanted_ids(entries, "real", {}), {"a", "b"})
        self.assertEqual(wanted_ids(entries, "friendly", {}), {"a"})

    def test_ids_are_unioned_over_sizes_and_themes(self):
        data = {("412", "light", "#v"): {"real": {"ids": {"a"}}}, ("1280", "dark", "#v"): {"real": {"ids": {"b"}}}}
        self.assertEqual(union_ids(data, "real"), {"#v": {"a", "b"}})


if __name__ == "__main__":
    unittest.main()
