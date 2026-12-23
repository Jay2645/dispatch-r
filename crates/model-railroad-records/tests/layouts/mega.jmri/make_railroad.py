"""Builds the made-up railroad saved in this folder.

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
)
from jmri.jmrit.operations.rollingstock.engines import (
    EngineLengths,
    EngineManager,
    EngineModels,
    EngineTypes,
)
from jmri.jmrit.operations.routes import RouteManager
from jmri.jmrit.operations.trains import TrainManager
from jmri.jmrit.roster import Roster, RosterEntry

# The size of Miniatur Wunderland, from ARCH-8 in docs/REQUIREMENTS.md.
CARS = 13000
LOCOMOTIVES = 5000
TRAINS = 1321

TOWNS = 250
FIRST_CAR_NUMBER = 10000
FIRST_LOCOMOTIVE_NUMBER = 5000
SHORT_ADDRESSES = 100

ROADS = ["BVN", "C&E", "EAM", "LKR", "PHW"]
CAR_TYPES = ["Boxcar", "Caboose", "Coach", "Flat", "Hopper", "Tank"]
COLORS = ["Black", "Blue", "Green", "Red", "Silver"]
LENGTHS = ["40", "50", "60"]
MODELS = ["RS-1", "SD45"]
OWNERS = ["Club", "Sam"]
YARDS = ["Yard 1", "Yard 2"]


def manager(manager_class):
    return jmri.InstanceManager.getDefault(manager_class)


def set_names(list_class, names):
    manager(list_class).setNames(array(names, String))


def shorten_lists():
    """Cuts down the lists of car types, colors, and so on that JMRI offers.

    JMRI saves the whole of each list, so short lists keep the files short.
    """
    set_names(CarTypes, CAR_TYPES)
    set_names(CarRoads, ROADS)
    set_names(CarColors, COLORS)
    set_names(CarLengths, LENGTHS)
    set_names(CarOwners, OWNERS)
    set_names(EngineTypes, ["Diesel"])
    set_names(EngineModels, MODELS)
    set_names(EngineLengths, LENGTHS)


def pick_in_rotation(items, index):
    return items[index % len(items)]


def add_track(town, name, track_type):
    track = town.addTrack(name, track_type)
    track.setLength(9000)
    return track


def add_town(index):
    town = manager(LocationManager).newLocation("Town " + str(index + 1))
    for yard in YARDS:
        add_track(town, yard, Track.YARD)
    add_track(town, "Interchange", Track.INTERCHANGE)

    # When a train sets out a car on a quick-service track, JMRI adds a clone
    # of that car.
    for spur in ["Dock", "Mill"]:
        add_track(town, spur, Track.SPUR).setQuickServiceEnabled(True)
    return town


def set_common_values(stock, index):
    stock.setColorName(pick_in_rotation(COLORS, index // 11))
    stock.setBuilt(str(1950 + index % 50))
    stock.setOwnerName(pick_in_rotation(OWNERS, index // 5))


def place(stock, towns, index):
    town = pick_in_rotation(towns, index)
    yard = town.getTrackByName(pick_in_rotation(YARDS, index // len(towns)), None)
    result = stock.setLocation(town, yard)
    if result != Track.OKAY:
        raise ValueError("JMRI could not place " + stock.toString() + ": " + result)


def add_car(towns, index):
    car = manager(CarManager).newRS(pick_in_rotation(ROADS, index), str(FIRST_CAR_NUMBER + index))
    car.setTypeName(pick_in_rotation(CAR_TYPES, index // 7))
    car.setLength(pick_in_rotation(LENGTHS, index // 3))
    car.setWeight("3.5")
    set_common_values(car, index)
    if index % 20 == 0:
        car.setComment("Check the couplers\nand the wheels")
    place(car, towns, index)


def add_engine(towns, index):
    number = str(FIRST_LOCOMOTIVE_NUMBER + index)
    engine = manager(EngineManager).newRS(pick_in_rotation(ROADS, index), number)
    engine.setModel(pick_in_rotation(MODELS, index))
    engine.setTypeName("Diesel")
    engine.setLength("60")
    set_common_values(engine, index)
    place(engine, towns, index)


def build_train(towns, index):
    name = "Train " + str(index + 1)
    route = manager(RouteManager).newRoute(name)
    route.addLocation(pick_in_rotation(towns, index))
    route.addLocation(pick_in_rotation(towns, index + 1))

    train = manager(TrainManager).newTrain(name)
    train.setRoute(route)
    train.setNumberEngines("1")
    if not train.build():
        raise ValueError("JMRI could not build " + name + ": " + train.getStatus())


def add_roster_entry(index):
    road = pick_in_rotation(ROADS, index)
    number = str(FIRST_LOCOMOTIVE_NUMBER + index)
    is_long = index >= SHORT_ADDRESSES
    entry = RosterEntry()
    entry.setId(road + " " + number)
    entry.setRoadName(road)
    entry.setRoadNumber(number)
    entry.setDccAddress(number if is_long else str(index + 1))
    entry.setLongAddress(is_long)
    entry.setModel(pick_in_rotation(MODELS, index))
    entry.setOwner(pick_in_rotation(OWNERS, index // 5))
    for function, label in enumerate(["Headlight", "Bell", "Horn"]):
        entry.setFunctionLabel(function, label)
    entry.ensureFilenameExists()
    Roster.getDefault().addEntry(entry)


def add_railroad():
    towns = [add_town(index) for index in range(TOWNS)]
    for index in range(CARS):
        add_car(towns, index)
    for index in range(LOCOMOTIVES):
        add_engine(towns, index)

    # JMRI cannot build a train until the railroad has been saved once.
    OperationsXml.save()
    for index in range(TRAINS):
        build_train(towns, index)
    OperationsXml.save()


shorten_lists()
add_railroad()
for locomotive in range(LOCOMOTIVES):
    add_roster_entry(locomotive)
Roster.getDefault().writeRoster()
