"""Tests scripts/check-comment-density.py. Run it from anywhere:

    python3 scripts/tests/test-check-comment-density.py

The tests that count real files need rustloc 0.29.0: on the path, or named by
the RUSTLOC environment variable. Without it they fail rather than skip, so a
missing counter is never mistaken for a pass.
"""

import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "check-comment-density.py"
RUSTLOC = os.environ.get("RUSTLOC", "rustloc")

spec = importlib.util.spec_from_file_location("check_comment_density", SCRIPT)
density = importlib.util.module_from_spec(spec)
spec.loader.exec_module(density)

PASS, OVER, TOOL = 0, 1, 2
SPREADS = density.derive(density.read_counts())


def item(label: str, code: int = 0, docs: int = 0, comments: int = 0, tests: int = 0, examples: int = 0) -> dict:
    stats = {"code": code, "docs": docs, "comments": comments, "tests": tests, "examples": examples}
    return {"label": label, "stats": stats}


def crate_with(code: int, docs: int, other: int) -> "density.Counts":
    return density.Counts(code=code, docs=docs, other=other)


class Kinds(unittest.TestCase):
    def test_module_parts_take_their_kind_from_the_name(self):
        self.assertEqual(density.kind_of("dispatchrr-equipment"), "library")
        self.assertEqual(density.kind_of("dispatchrr-equipment-server"), "server")
        self.assertEqual(density.kind_of("dispatchrr-equipment-screens"), "screens")

    def test_core_and_stand_alone_crates_are_libraries(self):
        self.assertEqual(density.kind_of("dispatchrr-core"), "library")
        self.assertEqual(density.kind_of("loconet"), "library")


class Lines(unittest.TestCase):
    """Comment counts just over and just under each limit, for each kind of crate."""

    def test_just_over_a_total_line_fails_and_just_under_passes(self):
        for kind, name in (("library", "a"), ("server", "a-server"), ("screens", "a-screens")):
            limit = density.LIMITS[kind]
            over = round(limit.total * 1000) + 1
            with self.subTest(kind=kind):
                self.assertFalse(density.verdict(name, crate_with(1000, over, 0))[0])
                self.assertTrue(density.verdict(name, crate_with(1000, over - 1, 0))[0])

    def test_just_over_an_other_line_fails_and_just_under_passes(self):
        for kind, name in (("library", "a"), ("server", "a-server"), ("screens", "a-screens")):
            limit = density.LIMITS[kind]
            over = round(limit.other * 1000) + 1
            with self.subTest(kind=kind):
                self.assertFalse(density.verdict(name, crate_with(1000, 0, over))[0])
                self.assertTrue(density.verdict(name, crate_with(1000, 0, over - 1))[0])

    def test_a_small_crate_is_never_failed(self):
        self.assertTrue(density.verdict("a-screens", crate_with(density.MIN_CODE - 1, 5000, 5000))[0])

    def test_no_comments_at_all_passes(self):
        self.assertTrue(density.verdict("a", crate_with(5000, 0, 0))[0])

    def test_a_listed_exception_passes_and_says_why(self):
        with mock.patch.dict(density.EXCEPTIONS, {"a": "every line on the stop path needs its reason"}):
            passed, said = density.verdict("a", crate_with(1000, 2000, 0))
        self.assertTrue(passed)
        self.assertIn("stop path", said)

    def test_the_report_fails_when_one_crate_is_over(self):
        counts = {"a": crate_with(1000, 0, 0), "b-server": crate_with(1000, 0, 500)}
        all_pass, table = density.report(counts, SPREADS)
        self.assertFalse(all_pass)
        self.assertIn(
            "| b-server | server | 1000 | 0.00 | 0.50 | 0.50 | above, above | other comments over 0.14 |", table
        )

    def test_the_report_places_a_crate_against_the_middle_half(self):
        # The library middle half of other comments is 0.02 to 0.08, of all comments 0.17 to 0.50.
        _, table = density.report({"a": crate_with(1000, 250, 50), "b": crate_with(1000, 250, 120)}, SPREADS)
        self.assertIn("| a | library | 1000 | 0.25 | 0.05 | 0.30 | within, within | passes |", table)
        self.assertIn("| b | library | 1000 | 0.25 | 0.12 | 0.37 | above, within | passes |", table)


CRATE_A = {"a": Path("crates/a")}


class Counting(unittest.TestCase):
    """rustloc's items are made up; the files they name exist, as the check reads their first lines."""

    def setUp(self):
        folder = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, folder)
        self.addCleanup(os.chdir, Path.cwd())
        os.chdir(folder)
        write(Path("crates/a/src/lib.rs"), "")

    def count(self, items):
        for i in items:
            if not Path(i["label"]).exists():
                write(Path(i["label"]), "")
        tracked = [Path(i["label"]) for i in items]
        return density.count(CRATE_A, items, tracked)["a"]

    def test_folders_deeper_in_a_crate_are_counted_whatever_their_names(self):
        counts = self.count(
            [
                item("crates/a/src/lib.rs", code=1000),
                item("crates/a/src/vendor/mod.rs", code=10, comments=5),
                item("crates/a/src/target/mod.rs", code=10, comments=5),
            ]
        )
        self.assertEqual((counts.code, counts.other), (1020, 10))

    def test_a_do_not_edit_note_is_not_a_generated_file(self):
        write(Path("crates/a/src/table.rs"), "// Do not edit without checking the specification.\n")
        counts = self.count(
            [item("crates/a/src/lib.rs", code=1000), item("crates/a/src/table.rs", code=10, comments=1)]
        )
        self.assertEqual((counts.code, counts.other), (1010, 1))

    def test_a_generated_file_is_left_out(self):
        write(Path("crates/a/src/opcodes.rs"), "// @generated by build tooling\n")
        counts = self.count(
            [item("crates/a/src/lib.rs", code=1000), item("crates/a/src/opcodes.rs", code=500, comments=500)]
        )
        self.assertEqual((counts.code, counts.other), (1000, 0))

    def test_comments_in_a_file_of_tests_only_are_not_counted(self):
        counts = self.count(
            [item("crates/a/src/lib.rs", code=1000, docs=10), item("crates/a/src/tests.rs", comments=400, tests=600)]
        )
        self.assertEqual((counts.code, counts.docs, counts.other), (1000, 10, 0))

    def test_comments_in_an_inline_test_module_are_counted(self):
        counts = self.count([item("crates/a/src/lib.rs", code=1000, comments=400, tests=600)])
        self.assertEqual(counts.other, 400)

    def test_fuzz_benches_and_examples_are_left_out(self):
        counts = self.count(
            [
                item("crates/a/src/lib.rs", code=1000),
                item("crates/a/fuzz/fuzz_targets/read.rs", code=50, comments=50),
                item("crates/a/benches/read.rs", code=50, comments=50),
                item("crates/a/examples/read.rs", examples=50),
            ]
        )
        self.assertEqual((counts.code, counts.other), (1000, 0))

    def test_a_file_rustloc_did_not_read_is_a_tool_error(self):
        tracked = [Path("crates/a/src/lib.rs"), Path("crates/a/src/wire.rs")]
        with self.assertRaisesRegex(density.ToolFailed, "crates/a/src/wire.rs"):
            density.count(CRATE_A, [item("crates/a/src/lib.rs", code=10)], tracked)

    def test_unread_fuzz_files_are_not_a_tool_error(self):
        tracked = [Path("crates/a/src/lib.rs"), Path("crates/a/fuzz/fuzz_targets/read.rs")]
        counts = density.count(CRATE_A, [item("crates/a/src/lib.rs", code=10)], tracked)
        self.assertEqual(counts["a"].code, 10)


class Rustloc(unittest.TestCase):
    def test_another_rustloc_version_is_a_tool_error(self):
        newer = mock.patch.object(density, "run", return_value="rustloc 0.30.0\n")
        with newer, self.assertRaisesRegex(density.ToolFailed, "0.30.0"):
            density.rustloc_items("rustloc")

    def test_output_that_is_not_rustloc_json_is_a_tool_error(self):
        not_json = mock.patch.object(density, "run", side_effect=[density.RUSTLOC_VERSION, "error: no workspace"])
        with not_json, self.assertRaises(density.ToolFailed):
            density.rustloc_items("rustloc")


class Limits(unittest.TestCase):
    def test_limits_are_the_lines_the_comparable_crates_give(self):
        derived = density.derive(density.read_counts())
        for kind, limit in density.LIMITS.items():
            with self.subTest(kind=kind):
                self.assertEqual(limit.total, round(derived[kind]["total"][3], 1))
                self.assertEqual(limit.other, round(derived[kind]["other"][3], 2))

    def test_code_quality_states_the_middle_halves_the_comparable_crates_give(self):
        rule = (ROOT / "CODE_QUALITY.md").read_text()
        for kind in ("library", "server", "screens"):
            low, _, high, _ = SPREADS[kind]["other"]
            with self.subTest(kind=kind):
                self.assertIn(f"{low:.2f} and {high:.2f} in a", " ".join(rule.split()))
        lib, server, screens = (density.LIMITS[k] for k in ("library", "server", "screens"))
        for stated in (
            f"pass {lib.total} in all in a library, or {server.total} in a server or screens part",
            f"pass {lib.other} in a library, {server.other} in a server part or {screens.other} in a screens part",
        ):
            with self.subTest(stated=stated):
                self.assertIn(stated, " ".join(rule.split()))
        median = SPREADS["library"]["total"][1]
        self.assertIn(f"around {median:.1f} in published library crates", " ".join(rule.split()))

    def test_the_readme_states_the_limits(self):
        readme = (ROOT / "scripts" / "comment-density" / "README.md").read_text()
        for kind, limit in density.LIMITS.items():
            with self.subTest(kind=kind):
                self.assertIn(f"| {kind.capitalize()} | {limit.total} | {limit.other} |", readme)

    def test_a_project_with_many_crates_weighs_as_much_as_one_with_one(self):
        def quartiles(big_crates):
            rows = [{"project": "big", "v": 1.0}] * big_crates
            rows += [{"project": "small", "v": 0.0}, {"project": "other", "v": 0.5}]
            return density.spread(rows, lambda row: row["v"])

        # Counted crate by crate, 30 crates at 1.0 would put the median at 1.0.
        self.assertEqual(quartiles(1)[1], quartiles(30)[1])


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def protocol_source() -> str:
    """Exactly 1,000 code lines of decoder, with a one-line doc on each public item."""
    parts = ["//! Reads frames.\n"]
    for i in range(200):
        parts.append(
            f"/// Reads field {i}.\npub fn field_{i}(b: &[u8]) -> Option<u8> {{\n    let x = b.get({i % 8})?;\n    let y = x.wrapping_add({i});\n    Some(y)\n}}\n"
        )
    return "".join(parts)


def annotated_tests() -> str:
    """Captured-message tests with a note on each byte group: far over the other line."""
    body = "".join(f"    // Byte {i}: opcode, then the address.\n" for i in range(400))
    return f"#[test]\nfn captured() {{\n{body}    assert_eq!(super::field_0(&[1]), Some(1));\n}}\n"


def documented_module(number: int, why_every: int) -> str:
    """A module written to every CODE_QUALITY.md comment rule.

    A `//!` paragraph, a doc on each public item, an "Errors" section on each
    fallible function, and a "why" comment on every why_every-th function,
    where a line follows an outside rule.
    """
    parts = [
        "//! Reads frames of a bus protocol.\n//!\n//! A frame is an opcode byte, a length byte, and the data.\n\n",
        "/// Why a frame was refused.\n#[derive(Debug, PartialEq)]\npub enum FrameError {\n",
        "    /// The frame is shorter than its length byte says.\n    Short,\n}\n\n",
    ]
    for i in range(10):
        why = "    // The specification sets the top bit on every opcode.\n" if i % why_every == 0 else ""
        parts.append(
            f"/// Reads the opcode of a frame of kind {number}-{i}.\n///\n/// # Errors\n///\n"
            f"/// [`FrameError::Short`] if the frame is shorter than its length byte says.\n"
            f"pub fn opcode_{i}(frame: &[u8]) -> Result<u8, FrameError> {{\n"
            f"    let first = frame.first().ok_or(FrameError::Short)?;\n{why}"
            f"    let opcode = first & 0x7F;\n    let length = frame.get(1).ok_or(FrameError::Short)?;\n"
            f"    if usize::from(*length) > frame.len() {{\n        return Err(FrameError::Short);\n    }}\n"
            f"    Ok(opcode.wrapping_add({i}))\n}}\n\n"
        )
    return "".join(parts)


def documented_crate(folder: Path, why_every: int) -> None:
    """Twelve documented modules: 1,140 code lines."""
    modules = [f"frames_{n}" for n in range(12)]
    write(folder / "src/lib.rs", "//! Frames of a bus protocol.\n\n" + "".join(f"pub mod {m};\n" for m in modules))
    for n, module in enumerate(modules):
        write(folder / f"src/{module}.rs", documented_module(n, why_every))


class RealFiles(unittest.TestCase):
    """The check run end to end on a throwaway workspace, counted by rustloc."""

    def setUp(self):
        if shutil.which(RUSTLOC) is None:
            self.fail(f"rustloc not found ({RUSTLOC}); install rustloc 0.29.0 or set RUSTLOC")
        self.repo = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.repo)
        write(self.repo / "Cargo.toml", '[workspace]\nmembers = ["crates/frames"]\nresolver = "2"\n')
        write(
            self.repo / "crates/frames/Cargo.toml", '[package]\nname = "frames"\nversion = "0.1.0"\nedition = "2021"\n'
        )

    def run_check(self) -> subprocess.CompletedProcess:
        subprocess.run(["git", "init", "-q"], cwd=self.repo, check=True)
        subprocess.run(["cargo", "generate-lockfile", "--offline", "-q"], cwd=self.repo, check=True)
        subprocess.run(["git", "add", "-A"], cwd=self.repo, check=True)
        command = [sys.executable, str(SCRIPT), "--rustloc", RUSTLOC]
        return subprocess.run(command, cwd=self.repo, capture_output=True, text=True, check=False)

    def test_annotated_tests_in_their_own_file_pass(self):
        write(self.repo / "crates/frames/src/lib.rs", protocol_source() + "#[cfg(test)]\nmod tests;\n")
        write(self.repo / "crates/frames/src/tests.rs", annotated_tests())
        result = self.run_check()
        self.assertEqual(result.returncode, PASS, result.stdout + result.stderr)
        # rustloc 0.29.0's counts: 1,000 code lines, 201 doc lines, and none of
        # the 400 comments in tests.rs. A new rustloc that counts differently fails here.
        self.assertIn("| frames | library | 1000 | 0.20 | 0.00 | 0.20 | below, within | passes |", result.stdout)

    def test_the_same_tests_inline_fail_the_other_line(self):
        write(
            self.repo / "crates/frames/src/lib.rs",
            protocol_source() + "#[cfg(test)]\nmod tests {\n" + annotated_tests() + "}\n",
        )
        result = self.run_check()
        self.assertEqual(result.returncode, OVER, result.stdout + result.stderr)
        self.assertIn(
            "| frames | library | 1000 | 0.20 | 0.40 | 0.60 | above, above | other comments over 0.18 |", result.stdout
        )

    def test_a_library_written_to_every_comment_rule_passes(self):
        documented_crate(self.repo / "crates/frames", why_every=2)
        result = self.run_check()
        self.assertEqual(result.returncode, PASS, result.stdout + result.stderr)
        # Counted by hand: 12 modules of 94 code lines (10 functions of 9, an
        # enum of 4) and 12 `pub mod` lines; 55 doc lines a module, plus one;
        # 5 "why" comments a module.
        self.assertIn("| frames | library | 1140 | 0.58 | 0.05 | 0.63 |", result.stdout)

    def test_a_screens_part_written_to_every_comment_rule_passes(self):
        write(self.repo / "Cargo.toml", '[workspace]\nmembers = ["crates/map-screens"]\nresolver = "2"\n')
        write(
            self.repo / "crates/map-screens/Cargo.toml",
            '[package]\nname = "map-screens"\nversion = "0.1.0"\nedition = "2021"\n',
        )
        documented_crate(self.repo / "crates/map-screens", why_every=5)
        result = self.run_check()
        self.assertEqual(result.returncode, PASS, result.stdout + result.stderr)
        # As the library above, with 2 "why" comments a module instead of 5.
        self.assertIn("| map-screens | screens | 1140 | 0.58 | 0.02 | 0.60 |", result.stdout)

    def test_a_fuzz_crate_with_its_own_workspace_is_left_out(self):
        write(self.repo / "crates/frames/src/lib.rs", protocol_source())
        write(
            self.repo / "crates/frames/fuzz/Cargo.toml",
            '[package]\nname = "frames-fuzz"\nversion = "0.0.0"\nedition = "2021"\n\n[workspace]\n',
        )
        write(self.repo / "crates/frames/fuzz/fuzz_targets/read.rs", "// Feeds random bytes in.\nfn main() {}\n")
        result = self.run_check()
        self.assertEqual(result.returncode, PASS, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
