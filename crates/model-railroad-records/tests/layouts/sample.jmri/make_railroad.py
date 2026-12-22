"""Builds this made-up railroad. JMRI runs the script; README.md has the steps."""

import jmri
from jarray import array
from java.lang import String
from jmri.jmrit.operations import OperationsXml
from jmri.jmrit.operations.locations import LocationManager, Track
from jmri.jmrit.operations.rollingstock.cars import CarTypes
from jmri.jmrit.operations.rollingstock.engines import EngineTypes

# JMRI runs this script as Python 2, which garbles a degree sign typed as text.
DEGREE_SIGN = chr(0xB0)


def manager(kind):
    return jmri.InstanceManager.getDefault(kind)


def shorten_type_lists():
    """JMRI saves every type under every track, so a short list keeps the file short."""
    manager(CarTypes).setNames(array(["Boxcar", "Caboose", "Hopper"], String))
    manager(EngineTypes).setNames(array(["Diesel", "Steam"], String))


def add_track(location, name, kind, length):
    track = location.addTrack(name, kind)
    track.setLength(length)
    return track


def add_locations():
    locations = manager(LocationManager)

    yard = locations.newLocation("Pine Hollow")
    yard.setComment('North end, <b>"the hollow"</b>\nOn a 20' + DEGREE_SIGN + " curve")
    add_track(yard, "Yard 1", Track.YARD, 500)
    add_track(yard, "Interchange", Track.INTERCHANGE, 300)

    mill = locations.newLocation("Elm & Ash Mill")
    add_track(mill, "Loading dock", Track.SPUR, 200).setComment("Two cars at most")

    staging = locations.newLocation("Staging")
    add_track(staging, "Staging 1", Track.STAGING, 800)

    shelf = locations.newLocation("Storage shelf")
    add_track(shelf, "Box A1", Track.YARD, 10000)

    locations.newLocation("Workbench")


shorten_type_lists()
add_locations()
OperationsXml.save()
