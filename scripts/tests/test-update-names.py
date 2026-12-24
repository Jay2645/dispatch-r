#!/usr/bin/env python3
"""Tests the script crates/railroad-names/update-names.py. This command runs the tests:

    python3 scripts/tests/test-update-names.py

The tests never use the internet. They use made-up data that looks like an answer from Wikidata.
"""

import importlib.util
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / "crates" / "railroad-names" / "update-names.py"
spec = importlib.util.spec_from_file_location("update_names", SCRIPT)
update_names = importlib.util.module_from_spec(spec)
spec.loader.exec_module(update_names)


def rows(item, marks, name, *others):
    """Builds the rows that Wikidata would send for one railroad.

    Each row has one reporting mark and one nickname. If a railroad has two
    marks and three nicknames, Wikidata sends six rows.
    """
    values = [
        {"item": item, "mark": mark, "name": name, "other": other} for mark in marks for other in others or [None]
    ]
    return [{key: {"value": value} for key, value in row.items() if value is not None} for row in values]


def lines(*railroads):
    answer = {"results": {"bindings": [row for railroad in railroads for row in railroad]}}
    return update_names.lines_from(answer)


class Lines(unittest.TestCase):
    def test_a_line_has_the_marks_then_the_name_then_the_other_names(self):
        monon = rows("Q1", ["MON", "CIL"], "Monon Railroad", "Monon Route", "Hoosier Line")
        self.assertEqual(lines(monon), ["CIL | MON | Monon Railroad | Hoosier Line | Monon Route"])

    def test_the_lines_are_in_alphabetical_order(self):
        railroads = [rows("Q1", ["CR"], "Conrail"), rows("Q2", ["CR"], "Central Railway")]
        self.assertEqual(lines(*railroads), ["CR | Central Railway", "CR | Conrail"])

    def test_identical_lines_are_written_once(self):
        ann_arbor = [rows(item, ["AA"], "Ann Arbor Railroad") for item in ("Q1", "Q2")]
        self.assertEqual(lines(*ann_arbor), ["AA | Ann Arbor Railroad"])

    def test_a_locomotive_with_its_own_mark_is_left_out(self):
        self.assertEqual(lines(rows("Q1", ["JPBX 305"], "Caltrain 305")), [])

    def test_a_railroad_with_no_name_besides_its_mark_is_left_out(self):
        self.assertEqual(lines(rows("Q1", ["XYZ"], None, "xyz")), [])

    def test_repeats_and_names_of_one_character_are_left_out(self):
        others = ["baltimore AND ohio", "Baltimore & Ohio", "B&O", "Q"]
        self.assertEqual(lines(rows("Q1", ["BO"], "Baltimore and Ohio", *others)), ["BO | Baltimore and Ohio | B&O"])

    def test_a_name_that_is_the_mark_of_another_railroad_stays(self):
        railroads = [rows("Q1", ["CP"], "Canadian Pacific", "CPR"), rows("Q2", ["CPR"], "CaterParrott Railnet")]
        self.assertEqual(lines(*railroads), ["CP | Canadian Pacific | CPR", "CPR | CaterParrott Railnet"])

    def test_a_name_with_the_separator_stops_the_script(self):
        with self.assertRaisesRegex(ValueError, r"Santa \| Fe"):
            lines(rows("Q1", ["ATSF"], "Santa | Fe"))


if __name__ == "__main__":
    unittest.main()
