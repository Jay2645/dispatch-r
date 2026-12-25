"""Builds counts.csv rows from rustloc's counts of the comparable crates.

    python3 scripts/comment-density/measure.py library SOURCE_ROOT COUNTS_DIR >> rows.csv
    python3 scripts/comment-density/measure.py apps SOURCE_ROOT COUNTS_DIR >> rows.csv

SOURCE_ROOT holds one folder per unpacked crate (library) or cloned project
(apps). COUNTS_DIR holds a file named <folder>.json for each of those folders,
with the output of `rustloc --by-file --output json <folder>`. The file is empty
if rustloc failed. See README.md beside this file for how the samples were
drawn. Rows are written without a header; counts.csv has one.

rustloc counts each source file. This script adds those counts up for each
crate. To find the crate of a file, it goes up through the folders until one has
a Cargo.toml with a [package] table. The apps sample leaves out every crate
under an examples, xtask, fuzz, bench, or test folder. Of the rest, a crate that
names dioxus, leptos, yew, sycamore, or freya in its Cargo.toml counts as a
screens part, and the others count as server parts. `counted()` in
check-comment-density.py decides which files count. A crate is left out if
rustloc did not read every file git tracks in it, or if it has under 1,000 code
lines. The output gives each app a number in place of its name.
"""

import csv
import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

MIN_CODE = 1000
SCREENS_DEPENDENCY = re.compile(r"^\s*\"?(dioxus|leptos|yew|sycamore|freya)[\w-]*\"?\s*(=|\.)", re.MULTILINE)
DOCS_REQUIRED = re.compile(r"(deny|warn|forbid)\s*\(\s*[^)]*missing_docs|missing_docs\s*=\s*\"?(deny|warn|forbid)")
NOT_A_PRODUCT = frozenset({"examples", "example", "xtask", "fuzz", "bench", "benches", "test", "tests", "testing"})
# This script uses `counted()` from the check to choose which files to count in
# the sample. The check uses the same function for Dispatch-R's crates.
_spec = importlib.util.spec_from_file_location(
    "check", Path(__file__).resolve().parents[1] / "check-comment-density.py"
)
check = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(check)
# Some projects commit their build output (`target`) or their Node (https://nodejs.org/) packages
# (`node_modules`). This script leaves out those two folders and every folder in
# `LEFT_OUT_FOLDERS`.
NOT_MEASURED = check.LEFT_OUT_FOLDERS | {"target", "node_modules"}

FIELDS = ("type", "project", "documented", "code", "docs", "comments")


def crate_folders(project: Path) -> list[Path]:
    """Folders with a [package] Cargo.toml, deepest first."""
    folders = []
    for toml in project.rglob("Cargo.toml"):
        if NOT_MEASURED & set(toml.relative_to(project).parts):
            continue
        if re.search(r"^\[package\]", toml.read_text(errors="replace"), re.MULTILINE):
            folders.append(toml.parent)
    return sorted(folders, key=lambda folder: len(folder.parts), reverse=True)


def owner(folders: list[Path], path: Path) -> Path | None:
    return next((folder for folder in folders if path.is_relative_to(folder)), None)


def requires_docs(project: Path, crate: Path) -> bool:
    """Whether the crate switches on `missing_docs` itself or through the workspace's lints."""
    texts = [
        (crate / name).read_text(errors="replace")
        for name in ("src/lib.rs", "src/main.rs", "Cargo.toml")
        if (crate / name).exists()
    ]
    takes_workspace_lints = any(
        "[lints]" in text and re.search(r"^\s*workspace\s*=\s*true", text, re.MULTILINE) for text in texts
    )
    if takes_workspace_lints and (project / "Cargo.toml").exists():
        texts.append((project / "Cargo.toml").read_text(errors="replace"))
    return any(DOCS_REQUIRED.search(text) for text in texts)


def tracked_files(project: Path) -> list[Path]:
    if not (project / ".git").exists():
        return [path.resolve() for path in project.rglob("*.rs")]
    listed = subprocess.run(["git", "-C", str(project), "ls-files", "*.rs"], capture_output=True, text=True, check=True)
    return [(project / line).resolve() for line in listed.stdout.splitlines()]


def crate_totals(project: Path, items: list[dict]) -> dict[Path, dict]:
    """Adds up the lines of each crate. If rustloc skipped a file, `read` is lower than `expected`."""
    folders = [folder.resolve() for folder in crate_folders(project)]
    totals = {folder: {"code": 0, "docs": 0, "comments": 0, "expected": 0, "read": 0} for folder in folders}
    for path in tracked_files(project):
        folder = owner(folders, path)
        if folder is not None and not NOT_MEASURED & set(path.relative_to(project.resolve()).parts):
            totals[folder]["expected"] += 1
    for item in items:
        path, stats = (project / item["label"]).resolve(), item["stats"]
        folder = owner(folders, path)
        if folder is None:
            continue
        totals[folder]["read"] += 1
        if not check.counted(path.relative_to(folder), stats, path):
            continue
        for key in ("code", "docs", "comments"):
            totals[folder][key] += stats[key]
    return totals


def rows_for(sample: str, project: Path, number: int, items: list[dict]) -> list[dict]:
    rows = []
    for folder, total in crate_totals(project, items).items():
        if total["read"] < total["expected"] or total["code"] < MIN_CODE:
            continue
        parts = {part.lower() for part in folder.relative_to(project.resolve()).parts}
        if sample == "apps" and (parts & NOT_A_PRODUCT or any("example" in part for part in parts)):
            continue
        cargo_toml = (folder / "Cargo.toml").read_text(errors="replace")
        if sample == "library":
            crate_type, name, documented = "library", project.name, ""
        else:
            crate_type = "screens" if SCREENS_DEPENDENCY.search(cargo_toml) else "server"
            name, documented = f"app-{number}", "yes" if requires_docs(project, folder) else "no"
        rows.append(
            {"type": crate_type, "project": name, "documented": documented}
            | {key: total[key] for key in ("code", "docs", "comments")}
        )
    return rows


def read_by_rustloc(counts: Path) -> bool:
    return counts.exists() and counts.stat().st_size > 0


def main() -> None:
    sample, source_root, counts_dir = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    writer = csv.DictWriter(sys.stdout, fieldnames=FIELDS, lineterminator="\n")
    # An empty counts file is a project rustloc could not read at all.
    projects = sorted(folder for folder in source_root.iterdir() if read_by_rustloc(counts_dir / f"{folder.name}.json"))
    for number, project in enumerate(projects, start=1):
        items = json.loads((counts_dir / f"{project.name}.json").read_text())["items"]
        writer.writerows(rows_for(sample, project, number, items))


if __name__ == "__main__":
    main()
