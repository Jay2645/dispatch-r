"""Compares two copies of a layout folder entry by entry.

When JMRI (https://www.jmri.org/) saves a file, it writes a new date into the
file and puts the entries in its own order. The bytes are then different even if
no entry changed. This module finds each XML entry by its name and compares the
values of the entry.
"""

import xml.etree.ElementTree as ET
from collections import Counter
from pathlib import Path

# An element is named by the first attribute in the list below that it has.
NAMING_ATTRIBUTES = ("id", "rosterId", "name", "num", "fileName", "item")
SCHEMA_NAMESPACE = "{http://www.w3.org/2001/XMLSchema-instance}"
# JMRI writes the time of the save into these elements.
STAMPS = frozenset({"dateUpdated"})
SEPARATOR = " > "


def label(element: ET.Element) -> str:
    """Returns a name such as "car PHW10" for an element."""
    names = [element.get(key) for key in NAMING_ATTRIBUTES if element.get(key) is not None]
    name = names[0] if names else element.findtext("key", "")
    return f"{element.tag} {name}".strip()


def values(element: ET.Element) -> dict[str, str]:
    """Gives the attributes and the text of one element."""
    found = {key: value for key, value in element.attrib.items() if not key.startswith(SCHEMA_NAMESPACE)}
    text = element.text or ""

    # JMRI stores a line break in some comments as the instruction <?p?>.
    for child in element:
        if child.tag is ET.ProcessingInstruction:
            text += f"<?{child.text}?>{child.tail or ''}"

    if text.strip():
        found["text"] = text.strip()

    return found


def walk(element: ET.Element, parent: str, found: dict[str, dict[str, str]]) -> None:
    seen = Counter()

    for child in element:
        if child.tag is ET.ProcessingInstruction or child.tag in STAMPS:
            continue

        name = label(child)
        seen[name] += 1
        repeat = f" #{seen[name]}" if seen[name] > 1 else ""
        path = f"{parent}{SEPARATOR if parent else ''}{name}{repeat}"
        found[path] = values(child)
        walk(child, path, found)


def entries(file: Path) -> dict[str, dict[str, str]]:
    """Returns a table of values, keyed by the path of each entry, such as "cars > car PHW200"."""
    parser = ET.XMLParser(target=ET.TreeBuilder(insert_pis=True))
    found = {}
    walk(ET.parse(file, parser).getroot(), "", found)
    return found


def changed_values(place: str, old: dict[str, str], new: dict[str, str]) -> list[str]:
    lines = []

    for key in sorted(old.keys() | new.keys()):
        if key not in new:
            lines.append(f"{place}: {key} {old[key]!r} was removed")
        elif key not in old:
            lines.append(f"{place}: {key} added as {new[key]!r}")
        elif old[key] != new[key]:
            lines.append(f"{place}: {key} changed from {old[key]!r} to {new[key]!r}")

    return lines


def inside(place: str, others: set[str]) -> bool:
    """If `others` holds a parent of this entry, returns True."""
    parts = place.split(SEPARATOR)
    return any(SEPARATOR.join(parts[:end]) in others for end in range(1, len(parts)))


def compare_files(before: Path, after: Path) -> list[str]:
    old = entries(before)
    new = entries(after)
    removed = old.keys() - new.keys()
    added = new.keys() - old.keys()
    lines = [f"{place}: removed" for place in removed if not inside(place, removed)]
    lines += [f"{place}: added" for place in added if not inside(place, added)]

    for place in old.keys() & new.keys():
        lines += changed_values(place, old[place], new[place])

    return sorted(lines)


def xml_files(folder: Path) -> set[str]:
    """Lists the XML files of a layout. The profile folder is left out."""
    paths = (path.relative_to(folder) for path in folder.rglob("*.xml"))
    return {path.as_posix() for path in paths if path.parts[0] != "profile"}


def compare_folders(before: Path, after: Path) -> list[str]:
    """Lists every entry that differs between two copies of a layout folder."""
    old = xml_files(before)
    new = xml_files(after)
    lines = [f"{path}: added" for path in sorted(new - old)]
    lines += [f"{path}: removed" for path in sorted(old - new)]

    for path in sorted(old & new):
        lines += [f"{path}: {line}" for line in compare_files(before / path, after / path)]

    return lines
