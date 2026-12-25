#!/usr/bin/env python3
"""Tests that only the listed crates may open files.

The list is in .ast-grep/rules/crate-does-io.yml. This script needs ast-grep
(https://ast-grep.github.io/), which the commit hook installs. Run the script
from the repository root:

    pre-commit run ast-grep-path-tests --all-files
"""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

RULES = Path.cwd() / ".ast-grep"


def is_refused(crate: str) -> bool:
    """Makes a crate with this name, has it open files, and runs the rules."""
    with tempfile.TemporaryDirectory() as folder:
        shutil.copytree(RULES, Path(folder, ".ast-grep"))
        code = Path(folder, "crates", crate, "src", "lib.rs")
        code.parent.mkdir(parents=True)
        code.write_text("//! Opens files.\nuse std::fs;\n")
        command = ["ast-grep", "scan", "--config", ".ast-grep/sgconfig.yml"]
        scan = subprocess.run(command, cwd=folder, capture_output=True, text=True, check=False)

    return "crate-does-io" in scan.stdout


class CratesThatOpenFiles(unittest.TestCase):
    def test_the_server_may_open_files(self) -> None:
        self.assertFalse(is_refused("dispatchrr-server"))
        self.assertFalse(is_refused("dispatchrr-server-shell"))

    def test_other_crates_may_not_open_files(self) -> None:
        self.assertTrue(is_refused("dispatchrr-core"))
        self.assertTrue(is_refused("dispatchrr-jmri-storage"))
        self.assertTrue(is_refused("a-stand-alone-crate"))


if __name__ == "__main__":
    unittest.main()
