#!/usr/bin/env python3
"""Reports what changes when a layout folder is loaded and saved again.

JMRI (https://www.jmri.org/) runs without a window while it loads and saves the
folder.

    python3 tools/layout-roundtrip/roundtrip.py --jmri <JMRI folder> <layout folder>

See README.md beside this file for what the report means.
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.parsers import expat
from xml.sax.saxutils import quoteattr

from compare import compare_folders

SAVE_SCRIPT = Path(__file__).resolve().parent / "save_again.py"
PROFILE_ID = "roundtrip"
TIME_LIMIT_SECONDS = 600
LOG_LINES_SHOWN = 30
OPERATIONS_KINDS = ("Car", "Engine", "Location", "Route", "Train")
# The space at the end is the separator that check_no_other_text gives the
# parser.
XINCLUDE = "http://www.w3.org/2001/XInclude "

PROFILE_PROPERTIES = f"profile.id={PROFILE_ID}\nprofile.name=Round trip\n"
# The profile has no connection to a layout and starts no server. When JMRI
# starts, it runs only the script that saves the layout again.
PROFILE_XML = """<?xml version="1.0" encoding="UTF-8"?>
<auxiliary-configuration xmlns="http://www.netbeans.org/ns/auxiliary-configuration/1">
  <startup xmlns="http://jmri.org/xml/schema/auxiliary-configuration/startup-4-3-5.xsd">
    <perform name={script} type="ScriptFile" class="jmri.util.startup.configurexml.PerformScriptModelXml"/>
  </startup>
</auxiliary-configuration>
"""
PROFILES_XML = """<?xml version="1.0" encoding="UTF-8"?>
<profileConfig>
  <profiles>
    <profile id="{id}" path={path}/>
  </profiles>
  <searchPaths>
    <path path="settings:" default="true"/>
  </searchPaths>
</profileConfig>
"""
# Without this file JMRI makes a new profile and opens that one.
APP_PROPERTIES = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE properties SYSTEM "http://java.sun.com/dtd/properties.dtd">
<properties>
<entry key="activeProfile">{PROFILE_ID}</entry>
<entry key="autoStart">true</entry>
</properties>
"""


class RoundTripError(Exception):
    """Raised when JMRI fails to run or to save the layout."""


def roster_file(layout: Path, name: str | None) -> str:
    """Returns the file name of a roster entry. If the name holds a folder, raises RoundTripError."""
    # JMRI saves the file of each entry, so a name such as "../x" would let a
    # layout from a stranger change a file outside the copy.
    if name != Path(name or "").name or name == "..":
        raise RoundTripError(f"{layout}: the roster entry file name {name!r} is not a plain file name.")

    return name


def check_no_other_text(file: Path) -> None:
    """If JMRI would read more text into this file than it holds, raises RoundTripError."""

    def refuse(*_):
        raise RoundTripError(f"{file} may pull in text from somewhere else, so the tool cannot check the file.")

    def element(name, _attributes):
        if name.startswith(XINCLUDE):
            refuse()

    def doctype(_name, _system, _public, has_declarations):
        if has_declarations:
            refuse()

    def instruction(target, _data):
        if target == "transform-xslt":
            refuse()

    parser = expat.ParserCreate(namespace_separator=" ")
    parser.StartElementHandler = element
    parser.ProcessingInstructionHandler = instruction
    # A DOCTYPE that holds declarations can make JMRI read other files. This
    # parser can skip a declaration that JMRI obeys, so refuse every
    # declaration.
    parser.StartDoctypeDeclHandler = doctype
    parser.Parse(file.read_bytes(), True)


def check_nothing_runs(layout: Path) -> None:
    """If the train file makes JMRI run a script or an automation, raises RoundTripError."""
    trains = layout / "operations/OperationsTrainRoster.xml"

    if not trains.is_file():
        return

    root = ET.parse(trains).getroot()
    scripts = list(root.iter("startUp"))
    automations = [entry.get("automationStartupId") for entry in root.iter("automationOptions")]

    # A script can change any file that you can change, and an automation can
    # move trains in the copy.
    if scripts or any(automations):
        raise RoundTripError(
            f"{layout}: JMRI runs a script or an automation when it opens this layout. "
            "Remove the startup scripts and the startup automation from a copy of the layout."
        )


def files_to_save(layout: Path) -> list[Path]:
    """Lists the layout files that JMRI has to save again."""
    names = [f"operations/Operations{kind}Roster.xml" for kind in OPERATIONS_KINDS]
    names += ["operations/Operations.xml", "roster.xml"]
    roster = layout / "roster.xml"

    if roster.is_file():
        listed = ET.parse(roster).getroot().iter("locomotive")
        names += [f"roster/{roster_file(layout, entry.get('fileName'))}" for entry in listed]

    return [layout / name for name in names if (layout / name).is_file()]


def age_files(files: list[Path]) -> None:
    """Sets the date of every file to 1970. If JMRI saves a file, the file gets a newer date."""
    for file in files:
        os.utime(file, (0, 0))


def not_saved(files: list[Path]) -> list[Path]:
    return [file for file in files if file.stat().st_mtime == 0]


def copy_layout(layout: Path, copy: Path) -> None:
    """Copies a layout and leaves out its profile. The profile may connect to real trains."""

    def left_out(folder, _names):
        return ["profile"] if Path(folder) == layout else []

    shutil.copytree(layout, copy, ignore=left_out)


def write_settings(settings: Path, copy: Path) -> None:
    profile = copy / "profile"
    profile.mkdir()
    (profile / "profile.properties").write_text(PROFILE_PROPERTIES, encoding="utf-8")
    script = quoteattr(str(SAVE_SCRIPT))
    (profile / "profile.xml").write_text(PROFILE_XML.format(script=script), encoding="utf-8")
    settings.mkdir()
    profiles = PROFILES_XML.format(id=PROFILE_ID, path=quoteattr(str(copy)))
    (settings / "profiles.xml").write_text(profiles, encoding="utf-8")
    (settings / "JmriFacelessConfig3.properties").write_text(APP_PROPERTIES, encoding="utf-8")


def run_jmri(java: str, jmri: Path, work: Path) -> str:
    """Starts JMRI with the settings in `work` and no window. Returns the JMRI version."""
    done = work / "done"
    log = work / "jmri.log"
    command = [
        java,
        "-Djava.awt.headless=true",
        f"-Djmri.prefsdir={work / 'settings'}",
        # If this setting is missing, JMRI reads and writes in the home folder
        # of the person who runs the tool.
        f"-Duser.home={work / 'home'}",
        f"-Droundtrip.done={done}",
        f"-Dpython.cachedir={work / 'python'}",
        "-cp",
        os.pathsep.join(["jmri.jar", "lib/*"]),
        "apps.JmriFaceless",
    ]

    with log.open("wb") as output:
        try:
            subprocess.run(
                command, cwd=jmri, stdout=output, stderr=subprocess.STDOUT, timeout=TIME_LIMIT_SECONDS, check=False
            )
        except subprocess.TimeoutExpired:
            output.write(f"Stopped after {TIME_LIMIT_SECONDS} seconds.\n".encode())

    if not done.is_file():
        tail = log.read_text(encoding="utf-8", errors="replace").splitlines()[-LOG_LINES_SHOWN:]
        raise RoundTripError("\n".join([f"{jmri}: JMRI did not finish saving. The end of its log:", *tail]))

    return done.read_text(encoding="utf-8")


def round_trip(java: str, jmri: Path, layout: Path, work: Path) -> tuple[str, list[str]]:
    """Returns the JMRI version and every entry that JMRI changed when it saved."""
    copy = work / "layout"
    copy_layout(layout, copy)
    expected = files_to_save(copy)
    age_files(expected)
    write_settings(work / "settings", copy)
    (work / "home").mkdir()
    version = run_jmri(java, jmri, work)
    missed = not_saved(expected)

    if missed:
        names = ", ".join(file.relative_to(copy).as_posix() for file in missed)
        raise RoundTripError(f"JMRI {version} did not save: {names}")

    return version, compare_folders(layout, copy)


def arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("layout", type=Path, help="the layout folder. The tool only reads this folder.")
    parser.add_argument(
        "--jmri",
        type=Path,
        action="append",
        required=True,
        help="the folder of an unpacked JMRI release. Give --jmri once for each version.",
    )
    parser.add_argument("--keep", type=Path, help="a new or empty folder to keep the saved copies and logs in")
    return parser.parse_args()


def check(options: argparse.Namespace) -> str:
    """Returns the path of Java. If an option or Java is unusable, raises RoundTripError."""
    java = shutil.which("java")

    if java is None:
        raise RoundTripError("Java is not installed. JMRI needs Java to run.")

    if not (options.layout / "roster.xml").is_file() and not (options.layout / "operations").is_dir():
        raise RoundTripError(f"{options.layout} has no roster.xml and no operations folder.")

    for jmri in options.jmri:
        if not (jmri / "jmri.jar").is_file():
            raise RoundTripError(f"{jmri} has no jmri.jar. Give the folder of an unpacked JMRI release.")

    for name in ("roster.xml", "operations/OperationsTrainRoster.xml"):
        if (options.layout / name).is_file():
            check_no_other_text(options.layout / name)

    check_nothing_runs(options.layout)

    if options.keep and options.keep.resolve().is_relative_to(options.layout.resolve()):
        raise RoundTripError(f"{options.keep} is inside the layout folder. Keep the copies somewhere else.")

    if options.keep and options.keep.exists() and any(options.keep.iterdir()):
        raise RoundTripError(f"{options.keep} is not empty.")

    return java


def report(options: argparse.Namespace, folder: Path) -> int:
    java = check(options)
    layout = options.layout.resolve()
    status = 0

    for number, jmri in enumerate(options.jmri, start=1):
        work = folder / str(number)
        work.mkdir(parents=True)
        version, changes = round_trip(java, jmri.resolve(), layout, work)
        sys.stdout.write(f"JMRI {version}, number of changes: {len(changes)}\n")
        sys.stdout.writelines(f"  {line}\n" for line in changes)
        status = 1 if changes else status

    return status


def main() -> int:
    options = arguments()

    try:
        if options.keep:
            return report(options, options.keep.resolve())

        with tempfile.TemporaryDirectory() as folder:
            return report(options, Path(folder))
    except (RoundTripError, OSError, ET.ParseError, expat.ExpatError) as error:
        sys.stderr.write(f"{error}\n")
        return 2


if __name__ == "__main__":
    sys.exit(main())
