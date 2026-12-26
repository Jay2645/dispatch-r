#!/usr/bin/env python3
"""Tests check-rust-versions-needed.py on throwaway workspaces.

The test needs cargo-msrv (https://github.com/foresterre/cargo-msrv). The test
installs old versions of Rust (https://www.rust-lang.org/) with rustup
(https://rustup.rs/).
Run it from the repository root:

    python3 scripts/tests/test-check-rust-versions-needed.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).resolve().parents[1] / "check-rust-versions-needed.py"

# Rust 1.88 was the first Rust to allow a `let` in a chain of conditions. Such a
# chain needs the 2024 edition.
NEEDS_1_88 = "pub fn f(a: Option<u8>) { if let Some(b) = a && b > 0 {} }\n"
NEEDS_NOTHING = "pub fn f() {}\n"


def write_crate(root, name, code, depends_on=""):
    crate = root / "crates" / name
    (crate / "src").mkdir(parents=True)
    dependency = f'{depends_on} = {{ path = "../{depends_on}" }}\n' if depends_on else ""
    manifest = f'[package]\nname = "{name}"\nedition = "2024"\nrust-version = "1.88"\n\n[dependencies]\n{dependency}'
    (crate / "Cargo.toml").write_text(manifest, encoding="utf-8")
    (crate / "src" / "lib.rs").write_text(code, encoding="utf-8")


class CheckRustVersionsNeeded(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        (self.root / "Cargo.toml").write_text('[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n', encoding="utf-8")

    def check(self, *options, environment=()):
        subprocess.run(["cargo", "generate-lockfile"], cwd=self.root, check=True, capture_output=True)
        return subprocess.run(
            [sys.executable, CHECK, *options],
            cwd=self.root,
            env={**os.environ, **dict(environment)},
            capture_output=True,
            text=True,
            check=False,
        )

    def test_a_number_that_can_be_lower_is_reported_with_the_lowest_that_works(self):
        write_crate(self.root, "roster", NEEDS_NOTHING)
        manifest = self.root / "crates" / "roster" / "Cargo.toml"
        before = manifest.read_text(encoding="utf-8")

        said = self.check()

        self.assertEqual(said.returncode, 1, said.stderr)
        self.assertIn(
            'crates/roster/Cargo.toml: `rust-version` is "1.88". The crate builds with Rust 1.85. Set `rust-version` to "1.85".',
            said.stdout,
        )
        self.assertEqual(manifest.read_text(encoding="utf-8"), before)

    def test_a_dry_run_lists_the_searches(self):
        write_crate(self.root, "roster", NEEDS_NOTHING)

        said = self.check("--dry-run")

        self.assertEqual(said.returncode, 0, said.stderr)
        self.assertEqual(said.stdout, "roster: would search from 1.85 to 1.88\n")

    def test_a_number_that_the_code_needs_is_accepted(self):
        write_crate(self.root, "roster", NEEDS_1_88)

        said = self.check()

        self.assertEqual(said.returncode, 0, said.stdout + said.stderr)

    def test_a_number_that_only_the_windows_code_needs_is_accepted(self):
        write_crate(self.root, "roster", f"#[cfg(windows)]\n{NEEDS_1_88}")

        said = self.check()

        self.assertEqual(said.returncode, 0, said.stdout + said.stderr)

    def test_a_number_that_a_dependency_needs_is_accepted(self):
        write_crate(self.root, "cars", NEEDS_1_88)
        write_crate(self.root, "roster", NEEDS_NOTHING, depends_on="cars")

        said = self.check()

        self.assertEqual(said.returncode, 0, said.stdout + said.stderr)

    # GitHub (https://github.com/) runs the check with this setting.
    def test_a_warning_does_not_count_as_needing_a_newer_rust(self):
        write_crate(self.root, "roster", "pub fn f() { let unused = 1; }\n")

        said = self.check(environment={"RUSTFLAGS": "-D warnings"})

        self.assertEqual(said.returncode, 1, said.stdout + said.stderr)

    def test_a_crate_that_does_not_build_at_all_stops_the_check(self):
        write_crate(self.root, "roster", "pub fn f() -> u8 { true }\n")

        said = self.check()

        self.assertEqual(said.returncode, 2, said.stdout + said.stderr)

    def test_a_number_that_only_the_browser_code_needs_is_accepted(self):
        write_crate(self.root, "cars", f'#[cfg(target_arch = "wasm32")]\n{NEEDS_1_88}')
        write_crate(self.root, "dispatchrr-web", NEEDS_NOTHING, depends_on="cars")

        said = self.check()

        self.assertEqual(said.returncode, 0, said.stdout + said.stderr)

    def test_one_run_reports_a_crate_and_the_crate_that_depends_on_it(self):
        write_crate(self.root, "cars", NEEDS_NOTHING)
        write_crate(self.root, "roster", NEEDS_NOTHING, depends_on="cars")

        said = self.check()

        self.assertIn("crates/cars/Cargo.toml", said.stdout, said.stderr)
        self.assertIn("crates/roster/Cargo.toml", said.stdout, said.stderr)

    # Cargo refuses a crate whose `rust-version` is lower than the number of a
    # crate that it depends on. The tests of `cars` need 1.88.
    def test_a_crate_is_not_told_to_go_below_a_crate_that_it_depends_on(self):
        write_crate(self.root, "cars", NEEDS_NOTHING)
        tests = self.root / "crates" / "cars" / "tests"
        tests.mkdir()
        (tests / "chain.rs").write_text(NEEDS_1_88, encoding="utf-8")
        write_crate(self.root, "roster", NEEDS_NOTHING, depends_on="cars")

        said = self.check()

        self.assertEqual(said.returncode, 0, said.stdout + said.stderr)


if __name__ == "__main__":
    unittest.main()
