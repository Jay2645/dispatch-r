#!/usr/bin/env python3
"""Checks that the roadmap covers every accepted record and inventory requirement.

A person who plans the next piece of work reads docs/ROADMAP.md. If the roadmap
leaves out a requirement, that person does not see it. If the roadmap has no
link to an accepted decision record, the script reports that record. If the
roadmap never names a requirement from docs/requirements/inventory.md, the
script reports that requirement. The script reads "INV-1 to INV-3" as INV-1,
INV-2, and INV-3.

A person has to check each status in the roadmap against the code. Run the
script from the repository root:

    python3 scripts/check-roadmap.py

Lists every found problem. If anything is wrong, the script exits with status 1.

Similar tools: lychee (https://lychee.cli.rs/) checks that each link leads
somewhere. scripts/check-doc-paths.py checks the files and headings that our
documents name. Both read only what a document already has in it.
"""

import re
import sys
from pathlib import Path

ROADMAP = Path("docs/ROADMAP.md")
RECORDS = "docs/architecture/0*.md"
REQUIREMENTS = Path("docs/requirements/inventory.md")


def requirements_named_in(text):
    for first, last in re.findall(r"\bINV-(\d+)(?:\s+to\s+INV-(\d+))?", text):
        yield from range(int(first), int(last or first) + 1)


def main():
    roadmap = ROADMAP.read_text(encoding="utf-8")
    problems = []
    for record in sorted(Path().glob(RECORDS)):
        link = f"architecture/{record.name}"
        is_accepted = "**Status:** Accepted" in record.read_text(encoding="utf-8")
        if is_accepted and f"({link}" not in roadmap:
            problems.append(f"{ROADMAP}: no line links to {link}. Add a line for this record.")

    written = re.findall(r"\*\*INV-(\d+)\.\*\*", REQUIREMENTS.read_text(encoding="utf-8"))
    for number in sorted({int(number) for number in written} - set(requirements_named_in(roadmap))):
        problems.append(f"{ROADMAP}: no line names INV-{number}. Add INV-{number} to the piece that builds it.")

    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
