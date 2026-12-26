"""The command line options, and the code that runs every check on every page."""

import argparse
import os
from collections import defaultdict
from concurrent.futures.process import BrokenProcessPool
from pathlib import Path
from typing import NamedTuple

from playwright.sync_api import Error as PlaywrightError

from . import compare
from .alfa import alfa_installed
from .axe import axe_installed
from .checklist import CANNOT_RUN, CHECKS
from .contract import ContractError, check_contract, contract_path, load_contract, write_contract
from .equalaccess import RUN_SIZES as EQUAL_ACCESS_SIZES
from .equalaccess import ace_installed
from .jobs import LOOK_STEPS, WorkPool
from .lighthouse import check_lighthouse, lighthouse_installed
from .long_language import pseudo_installed
from .output import complain, say
from .pages import read_pages
from .reading import READING_SIZES
from .report import Place, Report
from .server import Server
from .session import Run, vitals_installed
from .sheet import write_sheet
from .sizes import DEFAULT_SIZES, QUICK_SIZES, dims
from .sourcelint import BIN, SOURCE_CHECKS, check_source, sourcelint_installed


def build_parser(description):
    """The command line options."""
    ap = argparse.ArgumentParser(description=description, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("pages", nargs="*", help="page files or http(s) URLs")
    ap.add_argument(
        "--widths",
        help="window sizes in px; write each size as WIDTH or WIDTHxHEIGHT, and put commas between them (default: "
        + DEFAULT_SIZES
        + ")",
    )
    ap.add_argument("--quick", action="store_true", help="only a phone (412) and a desktop (1280) size")
    ap.add_argument(
        "--simulated",
        action="store_true",
        help="allow pages given as web addresses: only for a server that drives no real hardware, since every control is pressed",
    )
    ap.add_argument(
        "--themes",
        default="light,dark,contrast",
        help="themes: light, dark, contrast (high contrast: prefers-contrast more, the page's theme set to contrast, and AAA contrast limits)",
    )
    ap.add_argument(
        "--browser",
        choices=CANNOT_RUN,
        default="chromium",
        help="the browser that opens the pages: chromium (Chrome and Edge), firefox, or webkit (Safari)",
    )
    ap.add_argument("--looks", help="looks the page offers (default: the page's data-looks, else real,friendly)")
    ap.add_argument("--checks", default="", help="run only these checks (comma-separated names)")
    ap.add_argument("--skip", default="", help="leave these checks out")
    ap.add_argument(
        "--times",
        action="store_true",
        help="with the slow check, print every load time and how long a speed test of this computer took",
    )
    ap.add_argument("--list-checks", action="store_true", help="print the checks and exit")
    ap.add_argument(
        "--summary",
        help="also write the problems, deduped into one group per (check, view, element) with where they occur, to this file",
    )
    ap.add_argument(
        "--from-output",
        nargs="+",
        metavar="FILE",
        help="build the --summary from saved problem output (no browser); several files are merged",
    )
    ap.add_argument(
        "--sheet", help="write a contact sheet (reg-cli's HTML report of every view's screenshot) into this folder"
    )
    ap.add_argument(
        "--baseline",
        help="save screenshots and accessibility trees of every view at 412 and 1280 into this folder, for a later --compare",
    )
    ap.add_argument(
        "--compare",
        help="compare screenshots and accessibility trees against a folder saved with --baseline; differing views are reported and, with --sheet, shown",
    )
    ap.add_argument(
        "--deep-widths", default="320,1280", help="sizes where every control is clicked, hovered, and tabbed to (slow)"
    )
    ap.add_argument(
        "--contract",
        help="JSON file of each view's required control ids (default: <page>.screens.json beside the page file)",
    )
    ap.add_argument(
        "--write-contract", action="store_true", help="write the contract from the first look as found now, then exit"
    )
    ap.add_argument(
        "--jobs",
        type=int,
        default=max(1, (os.cpu_count() or 2) // 2),
        help="how many browsers work at once (default: half the CPUs)",
    )
    ap.add_argument("--home-view", default="#home", help="the address of the home view")
    add_storage_options(ap)
    return ap


def add_storage_options(ap):
    """The localStorage keys the page contract names."""
    ap.add_argument(
        "--look-keys",
        default="dr-look,dr-shell-look,dr-shell-look-board,dr-shell-defaultlook",
        help="localStorage keys that hold the look",
    )
    ap.add_argument(
        "--person-look-keys",
        default="dr-look,dr-shell-look",
        help="the look keys that hold a person's choices; loading a page must not change these keys",
    )
    ap.add_argument(
        "--theme-keys",
        default="dr-shell-theme,dr-theme",
        help="localStorage keys that hold the theme; set to 'contrast' for the contrast theme",
    )
    ap.add_argument(
        "--state-key",
        default="dr-state",
        help="localStorage key a page reads to show a declared state (see the contract's states)",
    )
    ap.add_argument(
        "--reading-keys",
        default="dr-text,dr-font,dr-spacing",
        help="localStorage keys of the reading settings (text size, font, spacing), tried in every combination",
    )
    ap.add_argument("--units-key", default="dr-units", help="localStorage key for units: in or cm")
    ap.add_argument(
        "--modules-off-key",
        default="dr-modules-off",
        help="localStorage key holding a JSON array of switched-off module names",
    )


def split_list(text):
    return [item for item in text.split(",") if item]


def sweep_page(run, pool, index, plan):
    """Sweeps every view at every size, theme, and look, in the pool. Returns (views found, control data)."""
    name = plan.targets[index].name
    items = [
        ("sweep", index, (Place(name, size, theme, look), size in plan.deep_sizes and theme == "light"))
        for size in plan.sizes
        for theme in plan.themes
        for look in plan.looks
    ]
    items.sort(key=lambda item: not item[2][1])  # the slow deep sweeps first, so no worker is left with one at the end
    views, data = set(), defaultdict(dict)
    for result in pool.map(items):
        run.merge_state(result["state"])
        views |= result["views"]
        for key, by_look in result["data"].items():
            data[key].update(by_look)
    return views, data


def run_page_steps(run, pool, index, plan, views):
    """The steps made once per look, at the largest deep size in the light theme."""
    if "light" not in plan.themes:
        return
    size = max(plan.deep_sizes, key=dims)
    wanted = [step for step, (names, _) in enumerate(LOOK_STEPS) if run.report.wants(*names)]
    items = [("steps", index, (look, sorted(views), size, step)) for look in plan.looks for step in wanted]
    if run.report.wants("reading-settings"):
        items += [("reading", index, (look, sorted(views), width)) for look in plan.looks for width in READING_SIZES]
    for result in pool.map(items):
        run.merge_state(result["state"])


def check_page(run, pool, index, plan):
    """Runs every check on one page."""
    target = plan.targets[index]
    path = contract_path(run.args, plan.files, target.name)
    contract = load_contract(path)
    found_looks = pool.map([("looks", index, None)])[0]
    if not found_looks["looks"]:  # the page did not open, so no other check can run
        run.merge_state(found_looks["state"])
        return None
    plan = plan._replace(looks=found_looks["looks"])
    views, data = sweep_page(run, pool, index, plan)
    if run.args.write_contract and path:
        write_contract(path, data, plan.looks)
        say(f"wrote {path}")
        return None
    check_contract(run.report, target.name, data, plan.looks, contract)
    compare.check_names_and_values(run, target.name)
    run_page_steps(run, pool, index, plan, views)
    return views, plan.looks


def run_speed_phase(run, found):
    """[slow]: runs with one worker alone, after everything else, so no other work slows the page."""
    if not run.report.wants("slow"):
        return
    pool = WorkPool(run.args, 1)
    try:
        items = [("speed", index, (look, sorted(views))) for index, (views, looks) in found.items() for look in looks]
        for result in pool.map(items):
            run.merge_state(result["state"])
    finally:
        pool.close()


def summarize_saved(args):
    """--from-output: builds the summary from saved problem lines."""
    out = Report.from_output(args.from_output).summary()
    if args.summary:
        Path(args.summary).write_text(out, encoding="utf-8")
    else:
        say(out)


def main(description):
    """Runs the tool. Returns the exit status: 0 clean, 1 problems found, 2 could not run."""
    ap = build_parser(description)
    args = ap.parse_args()
    cannot_run = CANNOT_RUN[args.browser]
    if args.list_checks:
        for name, what in CHECKS.items():
            if name not in cannot_run:
                say(f"{name:18} {what}")

        return 0
    if args.from_output:
        summarize_saved(args)
        return 0
    if not args.pages:
        ap.error("give at least one page")
    only, skip = split_list(args.checks), split_list(args.skip)
    for name in only + skip:
        if name not in CHECKS:
            ap.error(f"unknown check {name!r}; known: {', '.join(CHECKS)}")
        if name in only and name in cannot_run:
            ap.error(f"{args.browser} cannot run the check {name!r}")

    skip += sorted(cannot_run)
    args.look_keys, args.theme_keys = split_list(args.look_keys), split_list(args.theme_keys)
    args.person_look_keys, args.reading_keys = split_list(args.person_look_keys), split_list(args.reading_keys)
    args.only, args.skip = only, skip
    return check_pages(args, Report(only, skip))


class Plan(NamedTuple):
    """The pages to check, with the sizes, themes, and looks to check them at."""

    targets: list
    files: dict
    sizes: list
    themes: list
    looks: list
    deep_sizes: set


def make_plan(args, pages):
    sizes = split_list(args.widths or (QUICK_SIZES if args.quick else DEFAULT_SIZES))
    deep_sizes = set(split_list(args.deep_widths)) & set(sizes) or {min(sizes, key=dims), max(sizes, key=dims)}
    return Plan(pages.targets, pages.files, sizes, split_list(args.themes), [], deep_sizes)


BROWSER_CHECKS = [
    c for c in CHECKS if c not in SOURCE_CHECKS | {"lighthouse"}
]  # checks that need the workers' browsers


def check_in_browser(args, report, plan):
    """Opens the pages in browsers and runs the checks that need one. If a browser does not start, the function returns 2."""
    try:
        pool = WorkPool(args, args.jobs)
    except PlaywrightError as error:
        complain(f"could not start or reach the browser: {error}")
        return 2
    run = Run(None, args, report)
    if report.wants("equal-access") and not set(plan.sizes) & EQUAL_ACCESS_SIZES:
        sizes = " and ".join(sorted(EQUAL_ACCESS_SIZES, key=dims))
        report.add(
            Place("all", "all", "any", "any", "#all"),
            "cut-short",
            f"equal-access runs only at {sizes}, and none was asked for",
        )
    found = {}
    try:
        for index, _ in enumerate(plan.targets):
            found[index] = check_page(run, pool, index, plan)
    except BrokenProcessPool as error:  # a worker could not start its browser, or died
        complain(f"could not start or reach the browser in a worker: {error}")
        return 2
    finally:
        pool.close()
    run_speed_phase(run, {i: f for i, f in found.items() if f})
    compare.check_components(run)
    compare.check_job_navs(run)
    compare.check_titles(run)
    if args.sheet:
        write_sheet(run)
    return 0


# The outside tools, each with the checks that need it and the test that it is installed.
TOOLS = (
    (SOURCE_CHECKS, sourcelint_installed),
    (("lighthouse",), lighthouse_installed),
    (("axe", "pixel-contrast"), axe_installed),
    (("layout-shift", "slow"), vitals_installed),
    (("equal-access",), ace_installed),
    (("alfa",), alfa_installed),
    (("too-new",), sourcelint_installed),
    (("long-language",), pseudo_installed),
)


# The outside tools that an option needs: the option's name and the command, in lint/node_modules/.bin.
OPTION_TOOLS = (("sheet", "reg-cli"), ("compare", "odiff"))


def tools_missing(report, args):
    """True if this run needs an outside tool that is not installed. Prints how to install each missing one."""
    missing = [installed for checks, installed in TOOLS if report.wants(*checks) and not installed()]
    for option, command in OPTION_TOOLS:
        if getattr(args, option) and not (BIN / command).exists():
            complain(f"{command} (for --{option}) is not installed: run `npm ci --prefix tools/screen-check/lint`")
            missing.append(command)
    return bool(missing)


def contracts_readable(args, pages):
    """Loads each page's contract file. Prints an error and returns False at the first file that is not valid JSON.

    A page with no contract file passes.
    """
    try:
        for target in pages.targets:
            load_contract(contract_path(args, pages.files, target.name))
    except ContractError as error:
        complain(str(error))
        return False
    return True


def check_pages(args, report):
    """Checks every page, in a pool of workers. Returns the exit status."""
    if tools_missing(report, args):
        return 2
    server = Server()
    try:
        pages = read_pages(args, server)
        if pages is None or not contracts_readable(args, pages):
            return 2
        plan = make_plan(args, pages)
        # These two checks find the same problems in every theme. For this
        # reason, the tool does them only if it checks the light theme.
        if "light" in plan.themes:
            check_source(report, pages.files)  # reads the page file, before any browser starts
            check_lighthouse(report, pages.targets)
        if report.wants(*BROWSER_CHECKS):
            status = check_in_browser(args, report, plan)
            if status:
                return status
    finally:
        server.close()
    count = report.print()
    if args.summary:
        Path(args.summary).write_text(report.summary(), encoding="utf-8")
    return 1 if count else 0
