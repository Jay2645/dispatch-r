#!/usr/bin/env python3
"""Screen check: runs layout, readability, accessibility, and behavior checks on a page.

    python check.py path/to/*.html
    python check.py http://localhost:8080/ --simulated --widths 320,1280 --looks real
    python check.py page.html --quick --checks estop,axe
    python check.py page.html --browser firefox

The screen check opens each page in a real browser at phone, tablet, and
desktop sizes in every look and theme. It visits every "#view" the
page links to and prints one line per problem, followed by a count. If anything
is wrong, the tool exits with status 1. If the tool cannot run, it exits with
status 2.

`--list-checks` prints the checks. They are also listed in
screencheck/checklist.py and in README.md. A page has to meet the page contract
in README.md, because the checks rely on it. Each problem line has seven fields
with tabs between them. The sixth is the name of the check.
"""

import sys
import traceback

try:
    from screencheck.cli import main
except ImportError as error:
    sys.exit(f"check.py could not start ({error}): pip install -r tools/screen-check/requirements.txt")

COULD_NOT_RUN = 2

if __name__ == "__main__":
    try:
        sys.exit(main(__doc__))
    # Status 1 means that the page has problems. If the tool itself fails, the
    # tool exits with status 2.
    except Exception:  # noqa: BLE001
        traceback.print_exc()
        sys.exit(COULD_NOT_RUN)
