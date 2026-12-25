r"""Checks that JMRI (https://www.jmri.org/) keeps what Dispatch-R wrote into a layout folder.

    python3 tools/layout-roundtrip/check_edited.py \\
        --jmri <JMRI folder> <layout folder> <edited layout folder>

The first folder is the layout as it was. The second is a copy of the folder
that Dispatch-R has edited. JMRI loads and saves each one.
If JMRI makes a change to both folders, the change does not come from the edit,
and it is not reported. JMRI 5.18 gives a car without a color the color
Black. If a car or a locomotive never had a color, that change is not reported
for any release.

Exit status 1 means that JMRI changed something that Dispatch-R wrote. Status 2
means that the check could not run.
"""

import argparse
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.parsers import expat

from roundtrip import RoundTripError, check, round_trip

# Each pair holds a file of rolling stock and the tag name of its entries.
ROLLING_STOCK = (
    ("operations/OperationsCarRoster.xml", "car"),
    ("operations/OperationsEngineRoster.xml", "engine"),
)


def colorless(layout: Path, file: str, tag: str) -> dict[str, bool]:
    """Maps each car or locomotive ID to whether that entry has no color."""
    # A layout that has only a roster has no car file or engine file. For a
    # missing file, the result is empty.
    if not (layout / file).is_file():
        return {}

    entries = ET.parse(layout / file).getroot().iter(tag)
    return {entry.get("id", ""): entry.get("color") is None for entry in entries}


def made_black(original: Path, edited: Path) -> set[str]:
    """Returns a report line for each entry that JMRI could have colored Black."""
    lines = set()

    for file, tag in ROLLING_STOCK:
        before = colorless(original, file, tag)
        lines.update(
            f"{file}: {tag}s > {tag} {entry}: color added as 'Black'"
            for entry, is_colorless in colorless(edited, file, tag).items()
            if is_colorless and before.get(entry, True)
        )

    return lines


def unexpected(before: list[str], after: list[str], layouts: tuple[Path, Path]) -> list[str]:
    expected = set(before) | made_black(*layouts)
    return [line for line in after if line not in expected]


def arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("layout", type=Path, help="the layout folder before the edit")
    parser.add_argument("edited", type=Path, help="the layout folder after the edit")
    parser.add_argument(
        "--jmri",
        type=Path,
        action="append",
        required=True,
        help="the folder of an unpacked JMRI release. Give --jmri once for each version.",
    )
    return parser.parse_args()


def compare(options: argparse.Namespace, folder: Path) -> int:
    layouts = [options.layout.resolve(), options.edited.resolve()]
    status = 0

    for layout in layouts:
        java = check(argparse.Namespace(layout=layout, jmri=options.jmri, keep=None))

    for number, jmri in enumerate(options.jmri, start=1):
        reports = []

        for side, layout in enumerate(layouts):
            work = folder / f"{number}-{side}"
            work.mkdir()
            version, changes = round_trip(java, jmri.resolve(), layout, work)
            reports.append(changes)

        found = unexpected(reports[0], reports[1], (layouts[0], layouts[1]))
        sys.stdout.write(f"JMRI {version}, changes that JMRI made to the edited files: {len(found)}\n")
        sys.stdout.writelines(f"  {line}\n" for line in found)
        status = 1 if found else status

    return status


def main() -> int:
    options = arguments()

    try:
        with tempfile.TemporaryDirectory() as folder:
            return compare(options, Path(folder))
    except (RoundTripError, OSError, ET.ParseError, expat.ExpatError) as error:
        sys.stderr.write(f"{error}\n")
        return 2


if __name__ == "__main__":
    sys.exit(main())
