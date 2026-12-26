#!/usr/bin/env python3
"""Tests scripts/check-repeated-names.py: pre-commit run repeated-names-tests --all-files"""

import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-repeated-names.py"
CAR = "pub struct Car {\n    pub road_name: String,\n    owner: String,\n    color: String,\n    built: String,\n}\n"
CAR_VALUE = "enum CarValue {\n    RoadName(String),\n    Built(String),\n    Owner { name: String },\n    Color,\n}\n"


class RepeatedNames(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.list_separate_types("")

    def list_separate_types(self, text):
        path = self.root / "scripts/separate-types.toml"
        path.parent.mkdir(exist_ok=True)
        path.write_text(textwrap.dedent(text), encoding="utf-8")

    def add_crate(self, name, source, dependencies=""):
        folder = self.root / "crates" / name / "src"
        folder.mkdir(parents=True)
        (folder / "lib.rs").write_text(source, encoding="utf-8")
        manifest = f'[package]\nname = "{name}"\n\n[dependencies]\n{dependencies}\n'
        (folder.parent / "Cargo.toml").write_text(manifest, encoding="utf-8")

    def findings(self):
        command = [sys.executable, str(SCRIPT)]
        result = subprocess.run(command, cwd=self.root, capture_output=True, text=True, check=False)
        found = result.stdout.splitlines()
        self.advice = result.stderr
        self.assertEqual(result.returncode, 1 if found else 0, result.stderr)
        return found

    def test_an_enum_that_repeats_the_fields_of_a_struct_is_reported(self):
        self.add_crate("records", CAR + CAR_VALUE)
        expected = (
            "crates/records/src/lib.rs:1: the struct records::Car and the enum records::CarValue"
            " (crates/records/src/lib.rs:7) share 4 names: road_name, owner, color, built"
        )
        self.assertEqual(self.findings(), [expected])

    def test_types_of_two_dispatch_r_crates_are_compared(self):
        self.add_crate("dispatchrr-cars", CAR)
        self.add_crate("dispatchrr-web", CAR_VALUE)
        self.assertEqual(len(self.findings()), 1)

    def test_types_are_compared_if_one_crate_depends_on_the_other(self):
        self.add_crate("dispatchrr-storage", CAR, "records.workspace = true")
        self.add_crate("records", CAR_VALUE)
        self.assertEqual(len(self.findings()), 1)

    def test_types_of_two_crates_with_no_link_between_them_pass(self):
        self.add_crate("dispatchrr-cars", CAR)
        self.add_crate("records", CAR_VALUE)
        self.assertEqual(self.findings(), [])

    def test_three_shared_names_pass(self):
        self.add_crate("records", CAR + "struct Paint { road_name: String, owner: String, color: String }")
        self.assertEqual(self.findings(), [])

    def test_four_shared_names_out_of_seven_pass(self):
        same = "road_name: A, owner: A, color: A, built: A"
        car = f"struct Car {{ {same}, length: A, weight: A, load: A }}\n"
        train = f"struct Train {{ {same}, number: A, engineer: A, track: A }}\n"
        self.add_crate("records", car + train)
        self.assertEqual(self.findings(), [])

    def test_code_that_only_tests_use_is_left_out(self):
        self.add_crate("records", CAR + "#[cfg(test)]\n// Sample cars.\nmod tests {\n" + CAR_VALUE + "}\n")
        self.assertEqual(self.findings(), [])

    def test_a_file_of_tests_is_left_out(self):
        self.add_crate("records", CAR + "#[cfg(test)]\nmod tests;\n")
        (self.root / "crates/records/src/tests.rs").write_text(CAR_VALUE, encoding="utf-8")
        self.assertEqual(self.findings(), [])

    def test_a_listed_pair_passes_and_an_entry_can_hold_three_types(self):
        self.add_crate("records", CAR + CAR_VALUE + CAR.replace("Car", "Wagon"))
        self.list_separate_types(
            """\
            [[separate]]
            types = ["records::Wagon", "records::Car", "records::CarValue"]
            reason = "The wagon belongs to another railroad."
            """
        )
        self.assertEqual(self.findings(), [])

    def test_two_types_with_the_same_name_can_be_listed(self):
        self.add_crate("records", CAR + "mod saved {\n" + CAR + "}\n")
        self.assertEqual(len(self.findings()), 1)
        self.list_separate_types(
            '[[separate]]\ntypes = ["records::Car", "records::Car"]\nreason = "The second type is only for the file."\n'
        )
        self.assertEqual(self.findings(), [])

    def test_a_new_type_with_the_name_of_a_listed_type_is_reported(self):
        self.add_crate("records", CAR + CAR_VALUE + "mod saved {\n" + CAR + "}\n")
        self.list_separate_types(
            '[[separate]]\ntypes = ["records::Car", "records::CarValue"]\nreason = "CarValue holds one value."\n'
        )
        expected = (
            "crates/records/src/lib.rs:1: the struct records::Car and the struct records::Car"
            " (crates/records/src/lib.rs:14) share 4 names: road_name, owner, color, built"
        )
        self.assertEqual(self.findings(), [expected])
        self.assertIn("Name that problem in the entry", self.advice)

    def test_an_entry_without_a_reason_is_reported(self):
        self.add_crate("records", CAR + CAR_VALUE)
        self.list_separate_types('[[separate]]\ntypes = ["records::Car", "records::CarValue"]\nreason = " "\n')
        expected = "scripts/separate-types.toml: give a reason for the entry with records::Car."
        self.assertEqual(self.findings(), [expected])

    def test_a_listed_pair_that_shares_too_few_names_is_reported(self):
        load = "length: A, weight: A, load: A, track: A"
        both = f"road_name: A, owner: A, color: A, built: A, {load}"
        self.add_crate("records", CAR + f"struct Everything {{ {both} }}\nstruct Load {{ {load} }}\n")
        self.list_separate_types(
            """\
            [[separate]]
            types = ["records::Everything", "records::Car", "records::Load"]
            reason = "Everything has the fields of a car and of a load."
            """
        )
        expected = (
            "scripts/separate-types.toml: records::Car and records::Load do not share enough names to be in one entry."
            " Take one of the two out of the entry, or delete the whole entry."
        )
        self.assertEqual(self.findings(), [expected])
        self.assertEqual(self.advice, "")


if __name__ == "__main__":
    unittest.main()
