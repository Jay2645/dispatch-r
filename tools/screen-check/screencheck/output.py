"""Where the tool's own output goes: problems and notes to stdout, failures to stderr."""

import sys


def say(text=""):
    """Writes a line to standard output."""
    sys.stdout.write(text + "\n")


def complain(text):
    """Writes a line to standard error."""
    sys.stderr.write(text + "\n")
