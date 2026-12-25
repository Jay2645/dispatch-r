"""Fails when a file holds a personal detail, such as an e-mail address or a home folder.

Names and addresses reserved for examples pass. Run it from the repository root, with file
names to check only those:

    python3 scripts/check-personal-details.py
    python3 scripts/check-personal-details.py README.md

Lists every found problem. If anything is wrong, the script exits with status 1.

Similar tools: gitleaks (https://github.com/gitleaks/gitleaks) and pre-commit's pygrep hooks search
files for patterns too. This check also looks up which network addresses are reserved, and names
what to use instead.
"""

import ipaddress
import re
import subprocess
import sys
from pathlib import Path

# Lock files are written by tools, and name the authors of packages.
LOCK_FILES = {"Cargo.lock", "package-lock.json"}
# These files test the checks for private details, so they are full of made-up
# details.
SKIPPED = {"scripts/tests/test-check-personal-details.py", "scripts/tests/test-check-private-terms.py"}

# An image name such as `icon@2x.webp` is not an address.
EMAIL = re.compile(r"[\w.+-]+@(?!\dx\.)(?:[\w-]+\.)+[A-Za-z]{2,}\b")
# RFC 2606 reserves these names. The address of a git server starts with `git@`.
EXAMPLE_EMAIL = re.compile(r"^git@|[@.]example\.(?:com|net|org)$|\.(?:example|invalid|test)$")

# A standard's number, such as NMRA S-9.2.1.1, has a hyphen before the first digit.
NETWORK_ADDRESS = re.compile(r"(?<![\w.-])((?:\d{1,3}\.){3}\d{1,3})(/\d+)?(?!\w|\.\w)")
# RFC 5737 reserves these for examples.
EXAMPLE_NETWORKS = [ipaddress.ip_network(n) for n in ("192.0.2.0/24", "198.51.100.0/24", "203.0.113.0/24")]
# A range this wide, such as 10.0.0.0/8, identifies nobody. The ranges set aside for local
# networks are all at least this wide (RFC 1918 and RFC 3927).
WIDE_RANGE_PREFIX = 16

HOME_FOLDER = re.compile(
    r"(?<![\w.])(?:(?:/var)?/home/|(?:/mnt/[a-z])?/Users/|(?i:[A-Z]:\\{1,2}Users\\{1,2}))([\w.-]+)"
)
# GitHub (https://github.com/) runs the automatic checks under the user name `runner`.
EXAMPLE_PEOPLE = {"someone", "runner"}

# In code, `.local` is often the name of a field. If a name that ends in
# `.local` is in a web address, follows `@` or `ssh`, or comes before a port
# number, the script counts the name as a computer. In other places, the script
# takes the name for a field.
NETWORK_NAME = re.compile(
    r"(?:://|@|\bssh )[\w.-]+\.(?:local|lan|home\.arpa)\b(?!\.\w)|\b[\w-]+\.(?:local|lan|home\.arpa):\d+"
)


def is_private_address(text):
    """Whether this is the address of someone's computer, not a reserved one or a plain number."""
    try:
        address = ipaddress.ip_address(text)
    except ValueError:
        return False
    if address.is_loopback or address.is_unspecified or address.is_multicast or address.is_reserved:
        return False
    return not any(address in network for network in EXAMPLE_NETWORKS)


def is_wide_range(text):
    """Whether this is a whole range of addresses, too wide to point at one home network."""
    try:
        return ipaddress.ip_network(text).prefixlen <= WIDE_RANGE_PREFIX
    except ValueError:
        return False


def details_in(line):
    """Each personal detail in a line, with what to write in its place."""
    for match in EMAIL.finditer(line):
        if not EXAMPLE_EMAIL.search(match[0]):
            yield f"{match[0]} is an e-mail address; use one at example.com"

    for match in NETWORK_ADDRESS.finditer(line):
        if is_private_address(match[1]) and not is_wide_range(match[0]):
            yield f"{match[1]} is a network address; use one that starts with 192.0.2"

    for match in HOME_FOLDER.finditer(line):
        if match[1].rstrip(".") not in EXAMPLE_PEOPLE:
            yield f"{match[0]} is a home folder; use /home/someone"

    for match in NETWORK_NAME.finditer(line):
        yield f"{match[0]} is a computer on a home network; use station.example"


def files_to_read():
    """Every file git tracks or would track."""
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    listed = subprocess.run(command, capture_output=True, check=True, text=True).stdout
    return sorted({name for name in listed.split("\0") if Path(name).is_file()})


def main():
    found = 0
    for name in sys.argv[1:] or files_to_read():
        file = Path(name)
        if name in SKIPPED or file.name in LOCK_FILES:
            continue

        content = file.read_bytes()
        if b"\0" in content:
            continue

        for number, line in enumerate(content.decode("utf-8", "replace").splitlines(), 1):
            for detail in details_in(line):
                print(f"{name}:{number}: {detail}", file=sys.stderr)
                found += 1

    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
