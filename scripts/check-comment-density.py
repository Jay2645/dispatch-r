#!/usr/bin/env python3
"""Fails a crate that has far more comments than comparable crates of its type.

Run it from the repository root. It needs cargo, git, and rustloc 0.29.0:

    python3 scripts/check-comment-density.py [--rustloc PATH] [--summary FILE]
    python3 scripts/check-comment-density.py --derive

The script uses rustloc to count the comment lines and the non-test code lines
in every workspace crate. It works out two ratios for each crate. The first
ratio is the number of all comment lines divided by the number of code lines.
For the second ratio, the script leaves out the doc comments. LIMITS holds the
highest ratios allowed for each type of crate. A crate with 1,000 or more code
lines fails if either of its ratios is above the limit. A crate never fails for
having too few comments. The script prints a table of all the crates. If you
name a FILE, the script adds the table there too. CI uses this for the job
summary.

Lists every found problem. If anything is wrong, the script exits with status 1.
If git, cargo, or rustloc cannot run, the script exits with status 2. It does the
same if rustloc skips a file.

--derive works out the limits again from the counts of comparable crates in
scripts/comment-density/counts.csv. --derive also prints the median comment
ratio for each type of crate. Beside each median, it prints the ratios at the
25th and 75th percentiles. The tests check that LIMITS matches the limits that
--derive prints. See scripts/comment-density/README.md for the source of the
counts and the way the limits were chosen.

rustloc does the counting. If a file has a double quote inside single quotes
(`'"'`), tokei and cargo-warloc miscount the file. rustloc counts the file
correctly. rustloc can also tell which files are tests. The README compares
rustloc with the other two tools. This script sorts the crates into types,
compares each crate with its limits, and stops if rustloc skipped a file.
"""

import argparse
import csv
import json
import subprocess
import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

COUNTS = Path(__file__).resolve().parent / "comment-density" / "counts.csv"

# The script does not judge a crate with fewer code lines than this. In a crate
# that small, one 50-line doc block moves the ratio of all comments by 0.05 or
# more.
MIN_CODE = 1000
# Folders directly inside a crate that are left out: fuzz targets and
# benchmarks are test code that rustloc counts as code, xtask is build
# tooling, and vendor holds other people's code.
LEFT_OUT_FOLDERS = frozenset({"fuzz", "benches", "xtask", "vendor"})
# The marker generators put in a file's first lines; the sample's counts leave such files out too.
GENERATED_MARKER = "@generated"
HEADER_LINES = 15
# The values in LIMITS come from counts made with this version of rustloc.
# Another version may count differently.
RUSTLOC_VERSION = "rustloc 0.29.0"
EXIT_OVER = 1
EXIT_TOOL = 2
# For each ratio, the script subtracts the 25th percentile from the 75th. It
# multiplies the difference by this number. Then it adds the result to the 75th
# percentile to get the line that marks an outlier.
OUTLIER_WIDTHS = 1.5
QUARTILES = (0.25, 0.5, 0.75)


@dataclass(frozen=True)
class Limit:
    """Comment lines per code line above which a crate fails."""

    total: float
    other: float


LIMITS = {
    "library": Limit(total=1.0, other=0.18),
    "server": Limit(total=0.8, other=0.14),
    "screens": Limit(total=0.8, other=0.09),
}

# The crates listed here may go over a limit. Each entry gives the name of a
# crate and explains why that crate needs so many comments. Only the project's
# owner adds an entry.
EXCEPTIONS: dict[str, str] = {}


@dataclass
class Counts:
    """Non-test code lines, doc-comment lines, and other comment lines of one crate."""

    code: int = 0
    docs: int = 0
    other: int = 0

    def total_ratio(self) -> float:
        return (self.docs + self.other) / self.code

    def other_ratio(self) -> float:
        return self.other / self.code


class ToolFailed(Exception):
    """cargo, git, or rustloc could not be run, or rustloc skipped a file."""


def type_of(crate: str) -> str:
    """Works out a crate's type from its name.

    The server shell is treated like a `-server` crate, and the web shell like a
    `-screens` crate.
    """
    if crate.endswith(("-server", "-server-shell")):
        return "server"
    if crate.endswith(("-screens", "-web-shell")):
        return "screens"
    return "library"


def run(command: list[str]) -> str:
    try:
        result = subprocess.run(command, check=False, capture_output=True, text=True)
    except OSError as error:
        raise ToolFailed(f"{command[0]}: {error}") from error
    if result.returncode != 0:
        raise ToolFailed(f"{' '.join(command)} failed:\n{result.stderr}")
    return result.stdout


def workspace_crates() -> dict[str, Path]:
    """Crate name -> its folder relative to the repository root."""
    metadata = json.loads(run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"]))
    root = Path(metadata["workspace_root"])
    if root != Path.cwd().resolve():
        raise ToolFailed(f"run it from the workspace root, {root}")
    members = set(metadata["workspace_members"])
    return {
        package["name"]: Path(package["manifest_path"]).parent.relative_to(root)
        for package in metadata["packages"]
        if package["id"] in members
    }


def is_left_out(path: Path, crate_dir: Path) -> bool:
    return path.relative_to(crate_dir).parts[0] in LEFT_OUT_FOLDERS


def owner(crates: dict[str, Path], path: Path) -> str | None:
    """The crate whose folder holds the file; the deepest one when crates nest."""
    holders = [name for name, folder in crates.items() if path.is_relative_to(folder)]
    return max(holders, key=lambda name: len(crates[name].parts), default=None)


def expected_files(crates: dict[str, Path], tracked: list[Path]) -> set[Path]:
    """The tracked .rs files rustloc must read: those of a crate, outside left-out folders."""
    expected = set()
    for path in tracked:
        name = owner(crates, path)
        if name is not None and not is_left_out(path, crates[name]):
            expected.add(path)
    return expected


def is_generated(path: Path) -> bool:
    with path.open(errors="replace") as f:
        return GENERATED_MARKER in "".join(next(f, "") for _ in range(HEADER_LINES))


def counted(path_in_crate: Path, stats: dict, file: Path) -> bool:
    """Whether a file's lines count toward its crate. measure.py uses the same rule.

    Comments in a file of tests only are left out. rustloc cannot tell the
    comments of a test module written inside an ordinary file from the
    code's, so those count.
    """
    if path_in_crate.parts[0] in LEFT_OUT_FOLDERS or stats["examples"]:
        return False
    if stats["tests"] and not stats["code"]:
        return False
    return not is_generated(file)


def count(crates: dict[str, Path], items: list[dict], tracked: list[Path]) -> dict[str, Counts]:
    """Each crate's counts from rustloc's per-file items, run from the workspace root."""
    read = {Path(item["label"]) for item in items}
    missing = sorted(expected_files(crates, tracked) - read)
    if missing:
        raise ToolFailed("rustloc did not read: " + ", ".join(str(path) for path in missing))
    counts = {name: Counts() for name in crates}
    for item in items:
        path, stats = Path(item["label"]), item["stats"]
        name = owner(crates, path)
        if name is None or not counted(path.relative_to(crates[name]), stats, path):
            continue
        counts[name].code += stats["code"]
        counts[name].docs += stats["docs"]
        counts[name].other += stats["comments"]
    return counts


def verdict(crate: str, counts: Counts) -> tuple[bool, str]:
    """Decides whether the crate passes.

    Returns the answer and a short explanation to print beside the crate's name.
    """
    if counts.code < MIN_CODE:
        return True, f"not checked: under {MIN_CODE:,} code lines"
    limit = LIMITS[type_of(crate)]
    over = []
    if counts.total_ratio() > limit.total:
        over.append(f"all comments over {limit.total}")
    if counts.other_ratio() > limit.other:
        over.append(f"other comments over {limit.other}")
    if not over:
        return True, "passes"
    if crate in EXCEPTIONS:
        return True, f"{'; '.join(over)}; listed as an exception: {EXCEPTIONS[crate]}"
    return False, "; ".join(over)


def against_middle(value: float, quartiles: tuple[float, float, float, float]) -> str:
    """Where a ratio sits against the middle half of comparable crates."""
    low, _, high, _ = quartiles
    if value < low:
        return "below"
    if value > high:
        return "above"
    return "within"


def report(counts: dict[str, Counts], spreads: dict) -> tuple[bool, str]:
    """Checks every crate and builds a Markdown table with a row for each one.

    The first value returned is True if every crate passes.

    `spreads` comes from derive() and holds the quartiles of the comment ratios
    for each type of crate. Each crate has two comment ratios. One ratio counts
    every comment, and the other leaves out doc comments. The table shows
    whether each ratio is below, within, or above the middle half of similar
    crates.
    """
    lines = [
        "### Comment density",
        "",
        "| Crate | Type | Code lines | Doc | Other | Total | Other, total against the middle half | Result |",
        "|---|---|--:|--:|--:|--:|---|---|",
    ]
    all_pass = True
    for crate in sorted(counts):
        c = counts[crate]
        passed, said = verdict(crate, c)
        all_pass = all_pass and passed
        ratios = ("–", "–", "–", "–")
        if c.code:
            quartiles = spreads[type_of(crate)]
            other = against_middle(c.other_ratio(), quartiles["other"])
            total = against_middle(c.total_ratio(), quartiles["total"])
            ratios = (f"{c.docs / c.code:.2f}", f"{c.other_ratio():.2f}", f"{c.total_ratio():.2f}", f"{other}, {total}")
        lines.append(f"| {crate} | {type_of(crate)} | {c.code} | {' | '.join(ratios)} | {said} |")
    return all_pass, "\n".join(lines) + "\n"


def weighted_quantile(values: list[float], weights: list[float], fraction: float) -> float:
    """The quantile of weighted values, interpolated between midpoints (Hazen's rule)."""
    points = sorted(zip(values, weights, strict=True))
    total = sum(weights)
    positions, below = [], 0.0
    for _, weight in points:
        positions.append((below + weight / 2) / total)
        below += weight
    if fraction <= positions[0]:
        return points[0][0]
    for i in range(1, len(points)):
        if fraction <= positions[i]:
            share = (fraction - positions[i - 1]) / (positions[i] - positions[i - 1])
            return points[i - 1][0] + share * (points[i][0] - points[i - 1][0])
    return points[-1][0]


def spread(rows: list[dict], ratio) -> tuple[float, float, float, float]:
    """Quartiles and outlier line of a ratio, each crate weighted by 1 / its project's crates."""
    per_project = defaultdict(int)
    for row in rows:
        per_project[row["project"]] += 1
    weights = [1 / per_project[row["project"]] for row in rows]
    values = [ratio(row) for row in rows]
    low, median, high = (weighted_quantile(values, weights, q) for q in QUARTILES)
    return low, median, high, high + OUTLIER_WIDTHS * (high - low)


def read_counts(path: Path = COUNTS) -> list[dict]:
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    for row in rows:
        for key in ("code", "docs", "comments"):
            row[key] = int(row[key])
    return rows


def derive(rows: list[dict]) -> dict[str, dict[str, tuple[float, float, float, float]]]:
    """Works out how much the comment ratios vary within each type of crate.

    One set of figures counts all comments, and the other leaves out doc comments.

    Dispatch-R's crates require a doc comment on every public item. In the
    sample, most server crates and screens crates have almost no doc comments.
    Some server crates in the sample have the same requirement as Dispatch-R,
    but no screens crate has it. Server crates and screens crates have the same
    limit for all comments. To work out that limit, the script looks only at the
    server crates that have the requirement.
    """

    def total(row: dict) -> float:
        return (row["docs"] + row["comments"]) / row["code"]

    def other(row: dict) -> float:
        return row["comments"] / row["code"]

    by_type = defaultdict(list)
    for row in rows:
        by_type[row["type"]].append(row)
    documented_server = [row for row in by_type["server"] if row["documented"] == "yes"]
    return {
        "library": {"total": spread(by_type["library"], total), "other": spread(by_type["library"], other)},
        "server": {"total": spread(documented_server, total), "other": spread(by_type["server"], other)},
        "screens": {"total": spread(documented_server, total), "other": spread(by_type["screens"], other)},
    }


def print_derived() -> None:
    for crate_type, parts in derive(read_counts()).items():
        for part, (low, median, high, line) in parts.items():
            print(f"{crate_type:8} {part:5} median {median:.2f}  middle half {low:.2f}-{high:.2f}  line {line:.3f}")


def rustloc_items(rustloc: str) -> list[dict]:
    """rustloc's per-file counts for the workspace."""
    version = run([rustloc, "--version"]).strip()
    if version != RUSTLOC_VERSION:
        raise ToolFailed(f"the limits were drawn with {RUSTLOC_VERSION}, not {version}")
    output = run([rustloc, "--by-file", "--output", "json", "."])
    try:
        return json.loads(output)["items"]
    except (json.JSONDecodeError, KeyError) as error:
        raise ToolFailed(f"rustloc's output is not the JSON expected: {error}") from error


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--rustloc", default="rustloc", help="the rustloc program (default: rustloc on the path)")
    parser.add_argument("--summary", type=Path, help="a file to add the table to, such as $GITHUB_STEP_SUMMARY")
    parser.add_argument("--derive", action="store_true", help="print the lines worked out from counts.csv")
    args = parser.parse_args()
    if args.derive:
        print_derived()
        return 0
    try:
        crates = workspace_crates()
        tracked = [Path(line) for line in run(["git", "ls-files", "--", "*.rs"]).splitlines()]
        items = rustloc_items(args.rustloc)
        all_pass, table = report(count(crates, items, tracked), derive(read_counts()))
    except ToolFailed as error:
        print(f"check-comment-density: {error}", file=sys.stderr)
        return EXIT_TOOL
    print(table)
    if args.summary:
        with args.summary.open("a") as f:
            f.write(table)
    return 0 if all_pass else EXIT_OVER


if __name__ == "__main__":
    sys.exit(main())
