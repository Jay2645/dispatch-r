"""Saves a layout again from inside JMRI (https://www.jmri.org/).

When the profile has loaded, JMRI runs this file with
Jython (https://www.jython.org/). Jython cannot run version 3 of
Python (https://www.python.org/). Write this file in Python 2. roundtrip.py adds
this file to the profile. Do not run it yourself.
"""

import traceback

import java
import jmri
from jmri.jmrit.operations import OperationsXml
from jmri.jmrit.operations.locations import LocationManager, LocationManagerXml
from jmri.jmrit.operations.rollingstock.cars import CarManager, CarManagerXml
from jmri.jmrit.operations.rollingstock.engines import EngineManager, EngineManagerXml
from jmri.jmrit.operations.routes import RouteManager, RouteManagerXml
from jmri.jmrit.operations.setup import OperationsSetupXml
from jmri.jmrit.operations.trains import TrainManager, TrainManagerXml
from jmri.jmrit.roster import LocoFile, Roster

MANAGERS = (LocationManager, RouteManager, TrainManager, CarManager, EngineManager)
OPERATIONS_FILES = (
    LocationManagerXml,
    CarManagerXml,
    EngineManagerXml,
    RouteManagerXml,
    TrainManagerXml,
    OperationsSetupXml,
)


def save_operations():
    for manager in MANAGERS:
        jmri.InstanceManager.getDefault(manager)

    for kind in OPERATIONS_FILES:
        file = jmri.InstanceManager.getDefault(kind)

        if java.io.File(file.getDefaultOperationsFilename()).exists():
            file.setDirty(True)

    OperationsXml.save()


def save_roster():
    roster = Roster.getDefault()

    # If the layout has no roster index, do not let JMRI make a roster.
    if not java.io.File(roster.getRosterIndexPath()).exists():
        return

    for entry in roster.getAllEntries():
        # If an entry's file is missing, do not let JMRI make the file.
        if java.io.File(LocoFile.getFileLocation() + entry.getFileName()).exists():
            entry.updateFile()

    roster.writeRoster()


def save_layout():
    save_operations()
    save_roster()
    # Every step above has finished. Write the file that roundtrip.py checks
    # for.
    with open(java.lang.System.getProperty("roundtrip.done"), "w") as done:
        done.write(str(jmri.Version.name()))


try:
    save_layout()
except BaseException:
    traceback.print_exc()
    raise
finally:
    # JMRI keeps running after a startup script unless the script stops it.
    java.lang.System.exit(0)
