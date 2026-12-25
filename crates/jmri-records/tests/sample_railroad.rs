//! Reads the sample railroad in `tests/layouts/sample.jmri`.
//! [JMRI](https://www.jmri.org/) made the railroad by running the script
//! `make_railroad.py` in that folder. The expected values come from the script.

use jmri_records::{
    Car, Location, Locomotive, Place, RollingStock, RosterAddress, RosterEntry, Track, TrackType,
    TrainStatus, read_cars, read_locations, read_locomotives, read_roster,
};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsLocationRoster.xml");
const CARS: &[u8] = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsEngineRoster.xml");
const ROSTER: &[u8] = include_bytes!("layouts/sample.jmri/roster.xml");

fn track(id: &str, name: &str, track_type: TrackType, length: u32) -> Track {
    Track {
        id: id.to_owned(),
        name: name.to_owned(),
        track_type: Some(track_type),
        length: Some(length),
    }
}

fn location(id: &str, name: &str, comment: &str, tracks: Vec<Track>) -> Location {
    Location {
        id: id.to_owned(),
        name: name.to_owned(),
        comment: comment.to_owned(),
        tracks,
    }
}

#[test]
fn every_location_and_track_is_read_as_it_was_entered() {
    let expected = [
        location(
            "1",
            "Pine Hollow",
            "North end, <b>\"the hollow\"</b>\nOn a 20° curve",
            vec![
                track("1s1", "Yard 1", TrackType::Yard, 500),
                track("1s2", "Interchange", TrackType::Interchange, 300),
            ],
        ),
        location(
            "2",
            "Elm & Ash Mill",
            "",
            vec![track("2s1", "Loading dock", TrackType::Spur, 200)],
        ),
        location(
            "3",
            "Staging",
            "",
            vec![track("3s1", "Staging 1", TrackType::Staging, 800)],
        ),
        location(
            "4",
            "Storage shelf",
            "",
            vec![track("4s1", "Box A1", TrackType::Yard, 10000)],
        ),
        location("5", "Workbench", "", Vec::new()),
    ];
    assert_eq!(read_locations(LOCATIONS).unwrap(), expected);
}

fn rolling_stock(
    road: &str,
    number: &str,
    type_name: &str,
    length: u32,
    color: &str,
    place: Option<(&str, &str)>,
) -> RollingStock {
    RollingStock {
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        type_name: type_name.to_owned(),
        length: Some(length),
        color: color.to_owned(),
        built: String::new(),
        owner: String::new(),
        comment: String::new(),
        place: place.map(|(location, track)| Place {
            location_id: location.to_owned(),
            track_id: Some(track.to_owned()),
        }),
        location_unknown: false,
        out_of_service: false,
    }
}

fn car(road: &str, number: &str, type_name: &str, place: Option<(&str, &str)>) -> Car {
    Car {
        common: rolling_stock(road, number, type_name, 40, "Red", place),
        train: TrainStatus::default(),
        weight: "3.5".to_owned(),
        load: "E".to_owned(),
        kernel: String::new(),
    }
}

#[test]
fn every_car_is_read_as_it_was_entered() {
    let yard = Some(("1", "1s1"));

    let mut lead_hopper = car("C&E", "101", "Hopper", yard);
    lead_hopper.kernel = "Coal pair".to_owned();
    let mut second_hopper = car("C&E", "102", "Hopper", yard);
    second_hopper.kernel = "Coal pair".to_owned();

    let mut stored = car("PHW", "12345-7", "Boxcar", Some(("4", "4s1")));
    stored.common.length = Some(50);
    stored.common.built = "6-78".to_owned();
    stored.common.owner = "Sam".to_owned();
    stored.common.out_of_service = true;
    stored.common.comment = "Needs <b>new couplers</b>\nKeep below 20°".to_owned();

    let mut on_no_track = car("PHW", "200", "Boxcar", None);
    on_no_track.common.place = Some(Place {
        location_id: "5".to_owned(),
        track_id: None,
    });
    let nowhere = car("PHW", "201", "Boxcar", None);
    let mut lost = car("PHW", "202", "Boxcar", yard);
    lost.common.location_unknown = true;

    let cars = read_cars(CARS).unwrap();
    assert_eq!(
        cars.entries,
        [
            lead_hopper,
            second_hopper,
            stored,
            on_no_track,
            nowhere,
            lost
        ]
    );
    assert_eq!(cars.duplicates, []);
}

fn diesel(common: RollingStock, model: &str, horsepower: &str, weight_tons: &str) -> Locomotive {
    Locomotive {
        common,
        train: TrainStatus::default(),
        model: model.to_owned(),
        horsepower: Some(horsepower.to_owned()),
        weight_tons: Some(weight_tons.to_owned()),
        b_unit: false,
        consist: String::new(),
        leads_consist: false,
    }
}

#[test]
fn every_locomotive_is_read_as_it_was_entered() {
    let yard = Some(("1", "1s1"));

    let no_model = Locomotive {
        common: rolling_stock("C&E", "5", "", 40, "Green", None),
        train: TrainStatus::default(),
        model: String::new(),
        horsepower: None,
        weight_tons: None,
        b_unit: false,
        consist: String::new(),
        leads_consist: false,
    };

    // JMRI filled in this model's type, length, horsepower, and weight.
    let staged = rolling_stock("C&E", "6", "Diesel", 66, "Green", Some(("3", "3s1")));
    let sd45 = diesel(staged, "SD45", "3600", "195");

    let lead = Locomotive {
        consist: "Pair".to_owned(),
        leads_consist: true,
        ..diesel(
            rolling_stock("PHW", "10", "Diesel", 50, "Green", yard),
            "RS-1",
            "1000",
            "120",
        )
    };
    let booster = Locomotive {
        b_unit: true,
        consist: "Pair".to_owned(),
        ..diesel(
            rolling_stock("PHW", "10B", "Diesel", 50, "Green", yard),
            "RS-1B",
            "1000",
            "115",
        )
    };

    let mut same_model = diesel(
        rolling_stock("PHW", "11", "Diesel", 50, "Green", None),
        "RS-1",
        "1000",
        "120",
    );
    same_model.common.place = Some(Place {
        location_id: "5".to_owned(),
        track_id: None,
    });

    let locomotives = read_locomotives(LOCOMOTIVES).unwrap();
    assert_eq!(
        locomotives.entries,
        [no_model, sd45, lead, booster, same_model]
    );
    assert_eq!(locomotives.duplicates, []);
}

fn roster_entry(id: &str, file_name: &str, road: &str, number: &str) -> RosterEntry {
    RosterEntry {
        id: id.to_owned(),
        file_name: file_name.to_owned(),
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        maker: String::new(),
        model: String::new(),
        owner: String::new(),
        comment: String::new(),
        decoder_family: String::new(),
        decoder_model: String::new(),
        address: None,
    }
}

#[test]
fn every_roster_entry_is_read_as_it_was_entered() {
    // JMRI sorted the entries by the name of the locomotive. It also made up
    // the name of each locomotive's file.
    let mut visitor = roster_entry("C&E 1701", "C_E_1701.xml", "C&E", "1701");
    visitor.owner = "Sam".to_owned();
    visitor.comment = "Runs <b>warm</b>\nRest after 20 minutes".to_owned();
    visitor.address = Some(RosterAddress::Long(1701));
    let display = roster_entry("Display model", "Display_model.xml", "", "");
    let mut lead = roster_entry("PHW 10", "PHW_10.xml", "PHW", "10");
    lead.address = Some(RosterAddress::Short(10));

    assert_eq!(read_roster(ROSTER).unwrap(), [visitor, display, lead]);
}
