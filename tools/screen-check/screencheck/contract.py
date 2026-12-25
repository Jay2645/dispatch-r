"""The screens contract: which controls each view must have, in every look."""

import json
from collections import defaultdict
from pathlib import Path

from .report import Place

ANY = "any"  # standing in for a theme or look in a problem that is not about one


def contract_path(args, files, name):
    """Where a page's contract file is (--contract, or <page>.screens.json beside the page), if anywhere."""
    if args.contract:
        return Path(args.contract)
    return files[name].with_suffix(".screens.json") if name in files else None


class ContractError(Exception):
    """A contract file that cannot be read as JSON."""


def load_contract(path):
    """The contract's JSON, or {} if there is no file."""
    if not path or not path.exists():
        return {}
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise ContractError(f"{path} is not valid JSON: {error}") from error


def union_ids(data, look):
    """View -> every control id seen in this look over all sizes and themes."""
    out = defaultdict(set)
    for (_size, _theme, view), by_look in data.items():
        if look in by_look:
            out[view or "#start"] |= by_look[look]["ids"]
    return out


def wanted_ids(entries, look, restrictions):
    """Returns the IDs of the controls that a view must have in one look.

    An entry can be just an ID. If only some looks have a control, its entry can
    be {"id", "looks", "reason"}. `restrictions` is the "controls" map at the
    top level of the contract. Each key is an ID, and each value is {"looks",
    "reason"}. If an entry is just an ID, the function looks for that ID in the
    map. If the map has the ID, only the looks listed there have that control.
    """
    wanted = set()
    for entry in entries:
        control = entry if isinstance(entry, dict) else {"id": entry, **restrictions.get(entry, {})}
        if look in control.get("looks", [look]):
            wanted.add(control["id"])
    return wanted


def check_look(report, page, seen, contract, look):
    """One look against the contract: the same controls on every view."""
    place = Place(page, "all", ANY, look)
    for view, entries in sorted(contract["views"].items()):
        have = seen.get(view)
        if have is None:
            report.add(place.on_view(view), "parity", "view not reached in this look")
            continue
        want = wanted_ids(entries, look, contract.get("controls", {}))
        problems = []
        if want - have:
            problems.append("missing: " + ", ".join(sorted(want - have)))
        if have - want:
            problems.append("not in the contract: " + ", ".join(sorted(have - want)))
        if problems:
            report.add(place.on_view(view), "parity", "; ".join(problems))
    for view in sorted(set(seen) - set(contract["views"])):
        report.add(place.on_view(view), "parity", "view is not in the contract")


def check_contract(report, page, data, looks, contract):
    """[parity]: the contract lists the IDs of the controls on each view. If a look is missing one of them or has an
    extra one, this check reports it. If one look has the emergency stop, every look must have it."""
    if not contract.get("views"):
        report.add(Place(page, "all", ANY, ANY, "#all"), "parity", "no contract file (<page>.screens.json); see README")
        return
    for look in looks:
        check_look(report, page, union_ids(data, look), contract, look)
    for (size, theme, view), by_look in data.items():
        if len(by_look) > 1 and len({bool(v["estop"]) for v in by_look.values()}) > 1:
            report.add(Place(page, size, theme, ANY, view), "estop", "emergency stop is in only one look")


def write_contract(path, data, looks):
    """Writes a first contract from the Friendly look as found now (or the first look)."""
    reference = "friendly" if "friendly" in looks else looks[0]
    views = {v: sorted(ids) for v, ids in sorted(union_ids(data, reference).items())}
    Path(path).write_text(json.dumps({"looks": looks, "views": views}, indent=1) + "\n", encoding="utf-8")
