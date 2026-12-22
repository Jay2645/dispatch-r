"""Builds this made-up railroad. JMRI runs the script; README.md has the steps."""

import jmri
from jarray import array
from java.lang import String
from jmri.jmrit.operations import OperationsXml
from jmri.jmrit.operations.locations import LocationManager, Track
from jmri.jmrit.operations.rollingstock.cars import (
    CarColors,
    CarLengths,
    CarManager,
    CarRoads,
    CarTypes,
    KernelManager,
)
from jmri.jmrit.operations.rollingstock.engines import EngineTypes

# JMRI runs this script as Python 2, which garbles a degree sign typed as text.
DEGREE_SIGN = chr(0xB0)


def manager(kind):
    return jmri.InstanceManager.getDefault(kind)


def set_names(kind, names):
    manager(kind).setNames(array(names, String))


def shorten_lists():
    """JMRI saves every name on its lists, so short lists keep the files short."""
    set_names(CarTypes, ["Boxcar", "Caboose", "Hopper"])
    set_names(CarRoads, ["C&E", "PHW"])
    set_names(CarColors, ["Green", "Red"])
    set_names(CarLengths, ["40", "50"])
    set_names(EngineTypes, ["Diesel", "Steam"])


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


def add_car(road, number, kind, length):
    car = manager(CarManager).newRS(road, number)
    car.setTypeName(kind)
    car.setLength(length)
    car.setColorName("Red")
    car.setWeight("3.5")
    return car


def place(car, location_name, track_name=None):
    location = manager(LocationManager).getLocationByName(location_name)
    track = location.getTrackByName(track_name, None) if track_name else None
    result = car.setLocation(location, track)
    if result != Track.OKAY:
        raise ValueError(car.toString() + " cannot stand at " + location_name + ": " + result)


def add_cars():
    kernel = manager(KernelManager).newKernel("Coal pair")

    # The first car in a kernel becomes the lead car.
    for number in ["101", "102"]:
        hopper = add_car("C&E", number, "Hopper", "40")
        hopper.setKernel(kernel)
        place(hopper, "Pine Hollow", "Yard 1")

    stored = add_car("PHW", "12345-7", "Boxcar", "50")
    stored.setBuilt("6-78")
    stored.setOwnerName("Sam")
    stored.setOutOfService(True)
    stored.setComment("Needs <b>new couplers</b>\nKeep below 20" + DEGREE_SIGN)
    place(stored, "Storage shelf", "Box A1")

    place(add_car("PHW", "200", "Boxcar", "40"), "Workbench")
    add_car("PHW", "201", "Boxcar", "40")

    lost = add_car("PHW", "202", "Boxcar", "40")
    place(lost, "Pine Hollow", "Yard 1")
    lost.setLocationUnknown(True)


shorten_lists()
add_locations()
add_cars()
OperationsXml.save()
