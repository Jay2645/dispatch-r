"""[too-new]: Finds web features that some people's browsers do not have yet.

Baseline (https://web.dev/baseline) lists the features that every major browser has had for 30 months. ESLint
(https://eslint.org/) compares the elements and attributes of a page with the list, and stylelint
(https://stylelint.io/) compares the CSS. The plugins for both are pinned in lint/package.json.

Dispatch-R's web page builds each screen in the browser. The check waits until a screen is built, and then saves
its HTML and CSS.
"""

import subprocess
import tempfile
from pathlib import Path
from typing import NamedTuple

from .session import each_view
from .sourcelint import LINT, STYLELINT_EXIT, run_linter

ESLINT_EXIT = (0, 1)  # 1: problems found


class Piece(NamedTuple):
    """One piece of a page for the linters to check. It holds either the HTML of a view or the CSS of a stylesheet."""

    file_ending: str
    text: str


def is_stylesheet(response):
    return response.ok and response.request.resource_type == "stylesheet"


def pieces_of_views(run, target, views, place):
    """Collects the HTML and CSS of every view.

    Several views can share the same piece of HTML or CSS. The returned dictionary maps each piece to the first view
    that used it.
    """
    pieces, loaded = {}, []
    with run.browsing(place.size, place.theme, place.look) as ctx:
        ctx.on("response", loaded.append)
        for page, here in each_view(run, ctx, target, place, views):
            pieces.setdefault(Piece(".html", page.content()), here)
            for sheet in filter(is_stylesheet, loaded):
                pieces.setdefault(Piece(".css", sheet.text()), here)
            loaded.clear()
    return pieces


def html_findings(folder):
    """Finds the elements and attributes that are too new. Returns a file name and a message for each one."""
    config = LINT / "too-new.eslint.mjs"
    found = run_linter(
        "eslint", lambda out: ["--config", str(config), "-f", "json", "-o", str(out), "."], ESLINT_EXIT, folder
    )
    return [(Path(f["filePath"]).name, m["message"]) for f in found for m in f["messages"]]


def css_findings(folder):
    """Finds the CSS that is too new. Returns a file name and a message for each problem."""
    config = LINT / "too-new.stylelint.mjs"
    found = run_linter(
        "stylelint",
        lambda out: ["--config", str(config), "-f", "json", "--output-file", str(out), "*.{html,css}"],
        STYLELINT_EXIT,
        folder,
    )
    return [(Path(f["source"]).name, w["text"]) for f in found for w in f["warnings"]]


def check_too_new(run, target, views, place):
    """Reports the features that are too new.

    If several views use the same feature, the report names only the first view.
    """
    pieces = pieces_of_views(run, target, views, place)
    with tempfile.TemporaryDirectory() as name:
        folder, places = Path(name), {}
        for number, (piece, here) in enumerate(pieces.items()):
            file = folder / f"{number}{piece.file_ending}"
            file.write_text(piece.text, encoding="utf-8")
            places[file.name] = here
        try:
            found = html_findings(folder) + css_findings(folder)
        except (RuntimeError, OSError, subprocess.TimeoutExpired, ValueError) as error:
            message = f"too-new could not run: {str(error)[:200]}"
            run.report.add(place.on_view("#all"), "tool-error", message)
            return
    first = {}
    for file, message in found:
        first.setdefault(message, places[file])
    for message, here in first.items():
        run.report.add(here, "too-new", message)
