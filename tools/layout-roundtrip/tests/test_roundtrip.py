"""Tests of the round-trip tool. They need no copy of JMRI (https://www.jmri.org/)."""

import contextlib
import io
import os
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from compare import compare_folders
from roundtrip import (
    RoundTripError,
    age_files,
    check_no_other_text,
    check_nothing_runs,
    copy_layout,
    files_to_save,
    main,
    not_saved,
    write_settings,
)

CARS = "operations/OperationsCarRoster.xml"
TWO_CARS = '<c><cars><car id="A1" color="Red" /><car id="B2" color="Tan" /></cars></c>'


def layout(parent: Path, name: str, files: dict[str, str]) -> Path:
    folder = parent / name
    folder.mkdir()

    for path, text in files.items():
        (folder / path).parent.mkdir(parents=True, exist_ok=True)
        (folder / path).write_text(text, encoding="utf-8")

    return folder


class Tests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.work = Path(temporary.name)

    def compare(self, before: dict[str, str], after: dict[str, str]) -> list[str]:
        return compare_folders(layout(self.work, "before", before), layout(self.work, "after", after))

    def test_a_new_order_and_new_spacing_are_not_changes(self):
        swapped = '<c>\n  <cars>\n    <car color="Tan" id="B2"/>\n    <car id="A1" color="Red"/>\n  </cars>\n</c>'
        self.assertEqual(self.compare({CARS: TWO_CARS}, {CARS: swapped}), [])

    def test_a_changed_value_shows_the_old_and_the_new_value(self):
        after = TWO_CARS.replace("Tan", "Black")
        self.assertEqual(
            self.compare({CARS: TWO_CARS}, {CARS: after}),
            [f"{CARS}: cars > car B2: color changed from 'Tan' to 'Black'"],
        )

    def test_a_lost_car_and_an_added_value_are_listed(self):
        after = '<c><cars><car id="A1" color="Red" moves="0" /></cars></c>'
        self.assertEqual(
            self.compare({CARS: TWO_CARS}, {CARS: after}),
            [f"{CARS}: cars > car A1: moves added as '0'", f"{CARS}: cars > car B2: removed"],
        )

    def test_a_lost_line_break_in_a_roster_comment_is_listed(self):
        before = "<r><locomotive id='P'><comment>one<?p?>two</comment></locomotive></r>"
        after = before.replace("<?p?>", "")
        self.assertEqual(len(self.compare({"roster.xml": before}, {"roster.xml": after})), 1)

    def test_entries_without_a_name_of_their_own_are_told_apart_by_their_key(self):
        pair = "<keyvaluepair><key>{}</key><value>{}</value></keyvaluepair>"
        before = "<r>" + pair.format("Shelf", "A1") + pair.format("Show", "yes") + "</r>"
        after = "<r>" + pair.format("Show", "yes") + pair.format("Shelf", "B2") + "</r>"
        found = self.compare({"roster/p.xml": before}, {"roster/p.xml": after})
        self.assertEqual(found, ["roster/p.xml: keyvaluepair Shelf > value: text changed from 'A1' to 'B2'"])

    def test_what_jmri_stamps_on_every_save_is_not_a_change(self):
        before = (
            "<r xmlns:xsi='http://www.w3.org/2001/XMLSchema-instance' xsi:noNamespaceSchemaLocation='a.xsd'>"
            "<dateUpdated>2026-01-01</dateUpdated></r>"
        )
        after = "<r><!--Written by JMRI--><dateUpdated>2026-02-02</dateUpdated></r>"
        self.assertEqual(self.compare({"roster/p.xml": before}, {"roster/p.xml": after}), [])

    def test_new_and_missing_files_are_listed_and_the_profile_and_backups_are_not(self):
        found = self.compare(
            {CARS: TWO_CARS, "old.xml": "<a/>"},
            {CARS: TWO_CARS, "new.xml": "<a/>", "profile/profile.xml": "<a/>", CARS + ".bak": "x"},
        )
        self.assertEqual(found, ["new.xml: added", "old.xml: removed"])

    def test_every_file_that_jmri_has_to_save_is_named(self):
        roster = "<r><roster><locomotive fileName='PHW_10.xml'/></roster></r>"
        files = {CARS: TWO_CARS, "roster.xml": roster, "roster/PHW_10.xml": "<a/>", "roster/orphan.xml": "<a/>"}
        folder = layout(self.work, "layout", files)
        self.assertEqual(files_to_save(folder), [folder / CARS, folder / "roster.xml", folder / "roster/PHW_10.xml"])

    def test_a_file_that_jmri_did_not_save_is_caught(self):
        folder = layout(self.work, "layout", {CARS: TWO_CARS, "roster.xml": "<r/>"})
        expected = files_to_save(folder)
        age_files(expected)
        os.utime(folder / "roster.xml")
        self.assertEqual(not_saved(expected), [folder / CARS])

    def test_a_roster_file_name_that_leaves_the_roster_folder_is_refused(self):
        roster = "<r><roster><locomotive fileName='../../outside.xml'/></roster></r>"
        folder = layout(self.work, "layout", {"roster.xml": roster, "roster/a.xml": "<a/>"})

        with self.assertRaises(RoundTripError):
            files_to_save(folder)

    def test_the_copy_gets_no_profile(self):
        folder = layout(self.work, "layout", {CARS: TWO_CARS, "profile/profile.xml": "<a/>"})
        copy_layout(folder, self.work / "copy")
        found = sorted(path.relative_to(self.work / "copy").as_posix() for path in (self.work / "copy").rglob("*"))
        self.assertEqual(found, ["operations", CARS])

    def exit_status(self, *options: str) -> int:
        with (
            mock.patch("sys.argv", ["roundtrip.py", *options]),
            mock.patch("shutil.which", return_value="java"),
            contextlib.redirect_stderr(io.StringIO()),
        ):
            return main()

    def test_a_folder_that_is_not_jmri_gives_status_2(self):
        folder = layout(self.work, "layout", {"roster.xml": "<r/>"})
        self.assertEqual(self.exit_status("--jmri", str(self.work), str(folder)), 2)

    def test_a_keep_folder_that_holds_files_gives_status_2_and_keeps_them(self):
        folder = layout(self.work, "layout", {"roster.xml": "<r/>"})
        jmri = layout(self.work, "jmri", {"jmri.jar": ""})
        kept = layout(self.work, "kept", {"mine.txt": "keep me"})
        self.assertEqual(self.exit_status("--jmri", str(jmri), "--keep", str(kept), str(folder)), 2)
        self.assertEqual((kept / "mine.txt").read_text(encoding="utf-8"), "keep me")

    def test_a_layout_that_makes_jmri_run_something_of_its_own_gives_status_2(self):
        # JMRI 5.18 wrote these two entries into a train file.
        entries = (
            '<scripts><startUp name="x.py" /></scripts>',
            '<automationOptions automationStartupId="1" />',
        )
        jmri = layout(self.work, "jmri", {"jmri.jar": ""})

        for number, entry in enumerate(entries):
            with self.subTest(entry):
                trains = {"operations/OperationsTrainRoster.xml": f"<operations-config>{entry}</operations-config>"}
                folder = layout(self.work, f"layout{number}", trains)

                with self.assertRaises(RoundTripError):
                    check_nothing_runs(folder)

                with mock.patch("subprocess.run") as started:
                    self.assertEqual(self.exit_status("--jmri", str(jmri), str(folder)), 2)

                started.assert_not_called()

    def test_a_train_file_that_starts_nothing_is_accepted(self):
        # A shutdown script did not run when the tool opened a layout that
        # names one.
        scripts = '<scripts><shutDown name="x.py" /></scripts>'
        trains = f'<c>{scripts}<automationOptions automationStartupId="" /></c>'
        # JMRI writes this line at the top of a train file.
        doctype = '<!DOCTYPE c SYSTEM "/xml/DTD/operations-trains.dtd">'
        folder = layout(self.work, "layout", {"operations/OperationsTrainRoster.xml": doctype + trains})
        check_no_other_text(folder / "operations/OperationsTrainRoster.xml")
        check_nothing_runs(folder)

    def test_a_file_that_pulls_in_other_text_gives_status_2(self):
        include = "<r xmlns:other='http://www.w3.org/2001/XInclude'><other:include href='x.xml' /></r>"
        transform = "<?transform-xslt href='x.xsl'?><r />"
        entity = "<!DOCTYPE r [<!ENTITY % p SYSTEM 'x.dtd'> %p;]><r />"
        # JMRI obeys what follows a reference that it cannot read. The parser of
        # the tool does not.
        hidden = "<!DOCTYPE r [%u; <!ENTITY % p SYSTEM 'x.dtd'> %p;]><r />"
        default = "<!DOCTYPE r [%u; <!ATTLIST i xmlns CDATA 'http://www.w3.org/2001/XInclude'>]><r />"
        jmri = layout(self.work, "jmri", {"jmri.jar": ""})
        number = 0

        for name in ("roster.xml", "operations/OperationsTrainRoster.xml"):
            for text in (include, transform, entity, hidden, default):
                number += 1

                with self.subTest(name=name, text=text), mock.patch("subprocess.run") as started:
                    folder = layout(self.work, f"layout{number}", {name: text})
                    self.assertEqual(self.exit_status("--jmri", str(jmri), str(folder)), 2)
                    started.assert_not_called()

    def test_a_keep_folder_inside_the_layout_gives_status_2_and_writes_nothing(self):
        folder = layout(self.work, "layout", {"roster.xml": "<r/>"})
        jmri = layout(self.work, "jmri", {"jmri.jar": ""})
        kept = folder / "kept"
        self.assertEqual(self.exit_status("--jmri", str(jmri), "--keep", str(kept), str(folder)), 2)
        self.assertEqual(sorted(path.name for path in folder.iterdir()), ["roster.xml"])

    def test_the_profile_of_the_copy_runs_one_script_and_holds_nothing_else(self):
        copy = layout(self.work, "copy", {})
        write_settings(self.work / "settings", copy)
        root = ET.parse(copy / "profile/profile.xml").getroot()
        entries = [element.tag.split("}")[1] for element in root.iter()]
        self.assertEqual(entries, ["auxiliary-configuration", "startup", "perform"])


if __name__ == "__main__":
    unittest.main()
