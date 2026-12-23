"""Tests scripts/check-personal-details.py.

python3 scripts/tests/test-check-personal-details.py
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "check-personal-details.py"


def check(*lines: str) -> subprocess.CompletedProcess:
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "notes.md"
        file.write_text("\n".join(lines), encoding="utf-8")
        return subprocess.run([sys.executable, str(SCRIPT), str(file)], capture_output=True, text=True, check=False)


class PersonalDetails(unittest.TestCase):
    def refused(self, detail: str, *lines: str) -> None:
        for line in lines:
            with self.subTest(line):
                result = check("A clean line.", line)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn("notes.md:2: ", result.stderr)
                self.assertIn(detail, result.stderr)

    def allowed(self, *lines: str) -> None:
        for line in lines:
            with self.subTest(line):
                result = check(line)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_an_email_address_is_refused(self):
        self.refused("e-mail address", "Write to pat.lee+trains@quillmail.com.", "<a href='mailto:pat@club.org.uk'>")

    def test_an_address_reserved_for_examples_is_allowed(self):
        self.allowed("Write to sam@example.com.", "t@mail.example.org", "a@test.example", "b@x.invalid")

    def test_other_uses_of_an_at_sign_are_allowed(self):
        self.allowed("npm install axe-core@4.10.2", "actions/checkout@v7.0.1", "git@github.com:acme/x", "icon@2x.webp")

    def test_a_network_address_is_refused(self):
        self.refused("network address", "The station is at 172.20.5.6.", "http://10.1.2.3:12080/", "host = 81.2.69.142")

    def test_an_address_that_names_nobody_is_allowed(self):
        self.allowed("http://127.0.0.1:8080/", "bind 0.0.0.0", "mask 255.255.255.0", "mDNS uses 224.0.0.251")

    def test_a_network_address_reserved_for_examples_is_allowed(self):
        self.allowed("192.0.2.7", "198.51.100.4", "203.0.113.9")

    def test_a_wide_range_of_addresses_is_allowed(self):
        self.allowed("10.0.0.0/8", "172.16.0.0/12", "169.254.0.0/16")

    def test_one_computer_or_a_small_range_is_refused(self):
        self.refused("network address", "10.0.0.0", "172.20.5.6/16", "172.20.5.0/24")

    def test_a_number_that_only_looks_like_an_address_is_allowed(self):
        self.allowed("version 300.1.2.3", "firmware 1.2.3.4.5", "section 12.1.3", "NMRA S-9.2.1.1", "TN-9.2.1.1")

    def test_a_home_folder_is_refused(self):
        self.refused(
            "home folder",
            "Open /home/pat/trains.",
            "cd /Users/pat/layout",
            "/var/home/pat/x",
            "file:///home/pat/trains",
            "/mnt/c/Users/pat/x",
            r"C:\Users\pat\JMRI",
            r"c:\users\pat\JMRI",
            r'let folder = "C:\\Users\\pat\\JMRI";',
        )

    def test_a_made_up_home_folder_or_a_web_path_is_allowed(self):
        self.allowed("/home/someone/trains", r"C:\Users\someone", "https://example.com/home/news", "/home/")

    def test_a_home_network_name_is_refused(self):
        self.refused(
            "home network",
            "Open http://trainpi.local:12080.",
            "ssh pat@trainpi.local",
            "http://nas.lan/",
            "layout.home.arpa:80",
        )

    def test_code_and_file_names_with_local_in_them_are_allowed(self):
        self.allowed(
            "state = threading.local()",
            "if self.local:",
            "let x = config.local;",
            "config.lan = true",
            "CLAUDE.local.md",
        )

    def test_images_and_lock_files_are_skipped(self):
        for name, content in (("picture.png", b"\0 pat@quillmail.com"), ("package-lock.json", b"pat@quillmail.com")):
            with self.subTest(name), tempfile.TemporaryDirectory() as folder:
                file = Path(folder) / name
                file.write_bytes(content)
                result = subprocess.run([sys.executable, str(SCRIPT), str(file)], capture_output=True, check=False)
                self.assertEqual(result.returncode, 0)

    def test_a_mistyped_file_name_is_not_a_pass(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "no-such-file.md"], capture_output=True, check=False)
        self.assertNotEqual(result.returncode, 0)

    def test_with_no_names_every_file_git_does_not_ignore_is_read(self):
        with tempfile.TemporaryDirectory() as folder:
            for name, text in (
                (".gitignore", "*.local.md"),
                ("staged.md", "pat@quillmail.com"),
                ("new.md", "sam@quillmail.com"),
                ("mine.local.md", "lee@quillmail.com"),
            ):
                (Path(folder) / name).write_text(text, encoding="utf-8")
            env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
            subprocess.run(["git", "init", "-q"], cwd=folder, env=env, check=True)
            subprocess.run(["git", "add", "staged.md"], cwd=folder, env=env, check=True)
            command = [sys.executable, str(SCRIPT)]
            result = subprocess.run(command, cwd=folder, env=env, capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 1)
        self.assertIn("staged.md:1: ", result.stderr)
        self.assertIn("new.md:1: ", result.stderr)
        self.assertNotIn("mine.local.md", result.stderr)


if __name__ == "__main__":
    unittest.main()
