"""Builds a train on the made-up sample railroad in JMRI (https://www.jmri.org/).

JMRI then saves the railroad with its new train. To save the railroad with
another version of JMRI, follow sample.jmri/README.md.
"""

import jmri
from jmri.jmrit.operations import OperationsXml
from jmri.jmrit.operations.locations import LocationManager, Track
from jmri.jmrit.operations.rollingstock.cars import CarManager
from jmri.jmrit.operations.routes import RouteManager
from jmri.jmrit.operations.trains import TrainManager


def manager(manager_class):
    return jmri.InstanceManager.getDefault(manager_class)


def build_train():
    locations = manager(LocationManager)
    yard = locations.getLocationByName("Pine Hollow")
    mill = locations.getLocationByName("Elm & Ash Mill")

    # JMRI adds clones for a train that sets out on a quick-service track.
    dock = mill.getTrackByName("Loading dock", None)
    dock.setQuickServiceEnabled(True)
    # The train's two engines and three cars need more room than the dock had.
    dock.setLength(300)

    # The other cars at Pine Hollow are in a kernel or have an unknown location.
    boxcar = manager(CarManager).getByRoadAndNumber("PHW", "200")
    result = boxcar.setLocation(yard, yard.getTrackByName("Interchange", None))
    if result != Track.OKAY:
        raise ValueError("JMRI could not place the boxcar: " + result)

    route = manager(RouteManager).newRoute("Mill turn")
    route.addLocation(yard)
    route.addLocation(mill)

    train = manager(TrainManager).newTrain("Mill job")
    train.setRoute(route)
    train.setNumberEngines("2")
    if not train.build():
        raise ValueError("JMRI could not build the train: " + train.getStatus())


build_train()
OperationsXml.save()
