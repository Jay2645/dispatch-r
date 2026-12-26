"""Problems found, where they were found, and how they are printed."""

import re
from collections import defaultdict
from dataclasses import dataclass, replace
from pathlib import Path

from .output import say
from .sizes import sort_key


@dataclass(frozen=True)
class Place:
    """Where a check ran: a page at a size, theme, and look, on one view."""

    page: str
    size: str
    theme: str
    look: str
    view: str = ""
    note: str = ""  # what was done on the view, for the report only ("after save", "state:empty")

    def on_view(self, view):
        return replace(self, view=view, note="")

    def with_size(self, size):
        return replace(self, size=size)

    def with_note(self, note):
        return replace(self, note=note)

    def label(self):
        """The view as shown in a problem line."""
        return (self.view or "#start") + (" " + self.note if self.note else "")


# One printed problem line has seven fields joined by a tab (messages may hold spaces, never a tab):
# page, sizes, theme, look, view (with what was done on it, if anything), check, text.
SEPARATOR = "\t"
FIELDS = 7
ALWAYS_REPORTED = {"tool-error", "cut-short"}  # what the tool failed at or cut short
COUNT_LINE = re.compile(r"^\d+ problems$")


def format_line(fields):
    """A problem, given as its seven fields (see above), as the one line the tool prints."""
    *head, msg = fields
    return SEPARATOR.join([*head, " ".join(msg.split())])  # page text can hold tabs and line breaks


def parse_line(line):
    """The fields of a printed problem line, or a ValueError naming the line if it is not one."""
    fields = line.split(SEPARATOR)
    if len(fields) != FIELDS:
        raise ValueError(f"not a problem line (wanted {FIELDS} tab-separated fields, found {len(fields)}): {line!r}")
    return fields


def _generalize(text):
    """Takes the numbers out of a message, so the same problem on different sizes groups together."""
    text = re.sub(r"\s*\((after scrolling to the bottom|with \S+ open)\)", "", text)
    text = re.sub(r"\d+(\.\d+)?(px|ms|%)", "N", text)
    return re.sub(r"\b\d+x\d+\b", "NxN", text)


class Report:
    """Collects problems and prints them."""

    def __init__(self, only, skip):
        self.only, self.skip = set(only), set(skip)
        self.rows = {}

    def wants(self, *names):
        """True if any of these checks is switched on (so the work that finds them is worth doing)."""
        bases = [n.split(":")[0] for n in names]  # "axe:color-contrast" belongs to "axe"
        return any(n not in self.skip and (not self.only or n in self.only) for n in bases)

    def add(self, place, check, msg):
        """Records a problem.

        If the tool cannot finish part of its work, the report records that
        problem even if --checks does not name it. Otherwise, a run of only a
        few checks could look clean when the work was not done. Only --skip
        leaves such a problem out.
        """
        reported_anyway = check in ALWAYS_REPORTED and check not in self.skip
        if not reported_anyway and not self.wants(check):
            return
        key = (place.page, place.theme, place.look, place.label(), check, msg)
        self.rows.setdefault(key, set()).add(place.size)

    def add_all(self, place, pairs):
        """Adds [(check, text), ...] found at one place."""
        for check, msg in pairs:
            self.add(place, check, msg)

    def problems_for(self, place):
        """The (check, text) pairs found at one page, size, theme, look, and view."""
        wanted = (place.page, place.theme, place.look, place.label())
        return [(c, m) for (*where, c, m), sizes in self.rows.items() if tuple(where) == wanted and place.size in sizes]

    def lines(self):
        """The printed problem lines, sorted."""
        out = []
        for (page, theme, look, view, check, msg), sizes in self.rows.items():
            width = ",".join(sorted(sizes, key=sort_key))
            width += "px" if width[:1].isdigit() else ""
            out.append(format_line([page, width, theme, look, view, check, msg]))
        return sorted(out)

    def print(self):
        """Prints every problem and the count; returns the count."""
        lines = self.lines()
        if lines:
            say("\n".join(lines))
        say(f"{len(lines)} problems")
        return len(lines)

    def groups(self):
        """Problems deduped into one group per (page, check, view, element), with where each occurs."""
        groups = {}
        for (page, theme, look, view, check, msg), sizes in self.rows.items():
            base_view, _, opened = view.partition(" after ")
            group = groups.setdefault(
                (page, check, base_view, _generalize(msg)),
                {"sizes": set(), "themes": set(), "looks": set(), "opened": set()},
            )
            group["sizes"] |= sizes
            group["themes"].add(theme)
            group["looks"].add(look)
            if opened:
                group["opened"].add(opened)
        return groups

    def summary(self):
        """The deduped groups as text, with a count per check at the top."""
        groups = self.groups()
        per_check = defaultdict(int)
        for page, check, _, _ in groups:
            per_check[(page, check)] += 1
        lines = []
        for page in sorted({p for p, _ in per_check}):
            lines.append(f"{page}: {sum(n for (p, _), n in per_check.items() if p == page)} groups")
            counts = sorted(((n, c) for (p, c), n in per_check.items() if p == page), reverse=True)
            lines += [f"  {n:5d}  [{c}]" for n, c in counts]
        lines.append("")
        for (page, check, view, msg), g in sorted(
            groups.items(), key=lambda kv: (kv[0][0], kv[0][1], -len(kv[1]["sizes"]), kv[0][2], kv[0][3])
        ):
            sizes = ",".join(sorted(g["sizes"], key=sort_key))
            extra = f" (also with {len(g['opened'])} opened states)" if g["opened"] else ""
            lines.append(
                f"{page} {view} [{check}] {msg}\n      at {sizes}; {'/'.join(sorted(g['themes']))}; {'/'.join(sorted(g['looks']))}{extra}"
            )
        return "\n".join(lines) + "\n"

    @classmethod
    def from_output(cls, files):
        """A report rebuilt from saved problem output."""
        report = cls([], [])
        for name in files:
            for line in Path(name).read_text(encoding="utf-8").splitlines():
                if not line.strip() or COUNT_LINE.match(line) or line.startswith("note: "):
                    continue
                page, sizes, theme, look, label, check, msg = parse_line(line)
                view, _, note = label.partition(" ")
                for size in sizes.replace("px", "").split(","):
                    report.add(Place(page, size, theme, look, view, note), check, msg)
        return report
