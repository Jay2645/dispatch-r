//! Reads the railroad in `tests/layouts/sample.jmri`, which JMRI saved. The
//! expected values come from `make_railroad.py`, the script in that folder that
//! gave them to JMRI.

use model_railroad_records::{
    Car, Location, RollingStock, Track, TrackType, read_cars, read_locations,
};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsLocationRoster.xml");
const CARS: &[u8] = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");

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

fn car(road: &str, number: &str, type_name: &str, place: Option<(&str, &str)>) -> Car {
    Car {
        common: RollingStock {
            road_name: road.to_owned(),
            road_number: number.to_owned(),
            type_name: type_name.to_owned(),
            length: Some(40),
            color: "Red".to_owned(),
            built: String::new(),
            owner: String::new(),
            comment: String::new(),
            location_id: place.map(|(location, _)| location.to_owned()),
            track_id: place.map(|(_, track)| track.to_owned()),
            location_unknown: false,
            out_of_service: false,
        },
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
    on_no_track.common.location_id = Some("5".to_owned());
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
