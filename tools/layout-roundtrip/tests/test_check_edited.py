"""Tests of check_edited.py. They need no copy of JMRI (https://www.jmri.org/)."""

import argparse
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from check_edited import compare, unexpected

CARS = "operations/OperationsCarRoster.xml"
ENGINES = "operations/OperationsEngineRoster.xml"
FILE = '<c><cars><car id="NEW1" /><car id="RED1" color="Red" /><car id="LOST1" /></cars></c>'
ORIGINAL = '<c><cars><car id="LOST1" color="Red" /></cars></c>'
DROPPED = "roster/A.xml: locomotive-config > locomotive: decoderModes 'x' was removed"


class UnexpectedChanges(unittest.TestCase):
    def changes(self, before: list[str], after: list[str]) -> list[str]:
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "operations").mkdir()
            (Path(folder) / CARS).write_text(FILE, encoding="utf-8")
            original = Path(folder) / "original"
            (original / "operations").mkdir(parents=True)
            (original / CARS).write_text(ORIGINAL, encoding="utf-8")
            return unexpected(before, after, (original, Path(folder)))

    def test_a_change_that_the_unedited_layout_also_has_is_expected(self):
        self.assertEqual(self.changes([DROPPED], [DROPPED]), [])

    def test_a_change_that_only_the_edited_layout_has_is_reported(self):
        line = f"{CARS}: cars > car NEW1: removed"

        self.assertEqual(self.changes([DROPPED], [DROPPED, line]), [line])

    def test_black_on_a_car_without_a_color_is_expected(self):
        self.assertEqual(self.changes([], [f"{CARS}: cars > car NEW1: color added as 'Black'"]), [])

    def test_black_on_a_locomotive_without_a_color_is_expected(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "operations").mkdir()
            file = '<c><engines><engine id="NEW2" /></engines></c>'
            (Path(folder) / ENGINES).write_text(file, encoding="utf-8")
            layouts = (Path(folder) / "none", Path(folder))
            line = f"{ENGINES}: engines > engine NEW2: color added as 'Black'"

            self.assertEqual(unexpected([], [line], layouts), [])

    def test_every_other_color_change_is_reported(self):
        lines = [
            f"{CARS}: cars > car NEW1: color added as 'Red'",
            f"{CARS}: cars > car RED1: color changed from 'Red' to 'Black'",
            f"{CARS}: cars > car RED1: color added as 'Black'",
            f"{CARS}: cars > car GONE1: color added as 'Black'",
            f"{CARS}: cars > car LOST1: color added as 'Black'",
            f"{ENGINES}: engines > engine NEW1: color added as 'Black'",
        ]

        self.assertEqual(self.changes([], lines), lines)


class RosterOnly(unittest.TestCase):
    def test_a_layout_without_a_car_file_has_no_car_to_excuse(self):
        with tempfile.TemporaryDirectory() as folder:
            layouts = (Path(folder), Path(folder))

            self.assertEqual(unexpected([], [DROPPED], layouts), [DROPPED])


class Status(unittest.TestCase):
    def status(self, edited_changes: list[str]) -> int:
        with tempfile.TemporaryDirectory() as folder:
            edited = Path(folder) / "edited"
            (edited / "operations").mkdir(parents=True)
            (edited / CARS).write_text(FILE, encoding="utf-8")
            (Path(folder) / "operations").mkdir()
            (Path(folder) / CARS).write_text(ORIGINAL, encoding="utf-8")
            options = argparse.Namespace(layout=Path(folder), edited=edited, jmri=[Path(folder)])
            saved = [("5.16", [DROPPED]), ("5.16", edited_changes)]

            with (
                mock.patch("check_edited.check"),
                mock.patch("check_edited.round_trip", side_effect=saved),
                contextlib.redirect_stdout(io.StringIO()),
            ):
                return compare(options, Path(folder))

    def test_the_check_passes_if_jmri_kept_what_was_written(self):
        self.assertEqual(self.status([DROPPED]), 0)

    def test_the_check_fails_if_jmri_changed_what_was_written(self):
        self.assertEqual(self.status([f"{CARS}: cars > car NEW1: removed"]), 1)


if __name__ == "__main__":
    unittest.main()
