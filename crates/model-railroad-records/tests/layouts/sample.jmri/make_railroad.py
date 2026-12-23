"""Builds this made-up railroad.

scripts/save-sample-railroad.sh runs this script in JMRI (https://www.jmri.org/).
The steps to save the railroad again are in README.md.
"""

import jmri
from jarray import array
from java.lang import String
from jmri.jmrit.operations import OperationsXml
from jmri.jmrit.operations.locations import LocationManager, Track
from jmri.jmrit.operations.rollingstock.cars import (
    CarColors,
    CarLengths,
    CarManager,
    CarOwners,
    CarRoads,
    CarTypes,
    KernelManager,
)
from jmri.jmrit.operations.rollingstock.engines import (
    ConsistManager,
    EngineLengths,
    EngineManager,
    EngineModels,
    EngineTypes,
)
from jmri.jmrit.roster import Roster, RosterEntry

# JMRI runs this script in version 2 of Python (https://www.python.org/). If you type a degree sign
# in the script, that version garbles it.
DEGREE_SIGN = chr(0xB0)


def manager(manager_class):
    return jmri.InstanceManager.getDefault(manager_class)


def set_names(list_class, names):
    manager(list_class).setNames(array(names, String))


def shorten_lists():
    """JMRI saves every name on its lists, so short lists keep the files short."""
    set_names(CarTypes, ["Boxcar", "Caboose", "Hopper"])
    set_names(CarRoads, ["C&E", "PHW"])
    set_names(CarColors, ["Green", "Red"])
    set_names(CarLengths, ["40", "50"])
    set_names(CarOwners, ["Sam"])
    set_names(EngineTypes, ["Diesel", "Steam"])
    set_names(EngineModels, ["RS-1", "RS-1B", "SD45"])
    set_names(EngineLengths, ["40", "50", "66"])


def add_track(location, name, track_type, length):
    track = location.addTrack(name, track_type)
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


def add_car(road, number, car_type, length):
    car = manager(CarManager).newRS(road, number)
    car.setTypeName(car_type)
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


def add_engine(road, number, model):
    engine = manager(EngineManager).newRS(road, number)
    engine.setModel(model)
    engine.setColorName("Green")
    return engine


def set_model_values(engine, length, horsepower, tons):
    """JMRI gives these values to every engine of the same model."""
    engine.setTypeName("Diesel")
    engine.setLength(length)
    engine.setHp(horsepower)
    engine.setWeightTons(tons)


def add_engines():
    lead = add_engine("PHW", "10", "RS-1")
    set_model_values(lead, "50", "1000", "120")
    booster = add_engine("PHW", "10B", "RS-1B")
    set_model_values(booster, "50", "1000", "115")
    booster.setBunit(True)

    # The first engine in a consist becomes the lead engine.
    consist = manager(ConsistManager).newConsist("Pair")
    for engine in [lead, booster]:
        engine.setConsist(consist)
        place(engine, "Pine Hollow", "Yard 1")

    place(add_engine("PHW", "11", "RS-1"), "Workbench")

    add_engine("C&E", "5", "").setLength("40")

    # JMRI fills in the values for an SD45.
    place(add_engine("C&E", "6", "SD45"), "Staging", "Staging 1")


def add_roster_entry(name, road, number, address, is_long, groups):
    entry = RosterEntry()
    entry.setId(name)
    entry.setRoadName(road)
    entry.setRoadNumber(number)
    entry.setDccAddress(address)
    entry.setLongAddress(is_long)
    for group in groups:
        entry.putAttribute(Roster.getRosterGroupProperty(group), "yes")
    entry.ensureFilenameExists()
    Roster.getDefault().addEntry(entry)
    return entry


def add_roster():
    for group in ["Mill crew", "Show"]:
        Roster.getDefault().addRosterGroup(group)

    # Operations has this locomotive too.
    lead = add_roster_entry("PHW 10", "PHW", "10", "10", False, ["Mill crew", "Show"])
    lead.setFunctionLabel(0, "Headlight")
    lead.setFunctionLockable(0, True)
    lead.setFunctionLabel(2, "Horn")
    lead.setFunctionLockable(2, False)
    lead.putAttribute("Shelf", "Box A1")

    visitor = add_roster_entry("C&E 1701", "C&E", "1701", "1701", True, ["Show"])
    visitor.setOwner("Sam")
    visitor.setComment("Runs <b>warm</b>\nRest after 20 minutes")

    display = add_roster_entry("Display model", "", "", "", False, [])

    # The files hold no decoder settings, so there are none to pass.
    for entry in [lead, visitor, display]:
        entry.writeFile(None, None)
    Roster.getDefault().writeRoster()


shorten_lists()
add_locations()
add_cars()
add_engines()
OperationsXml.save()
add_roster()
