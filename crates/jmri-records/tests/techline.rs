//! Reads the layout in `tests/layouts/techline.jmri`, which
//! [JMRI](https://www.jmri.org/) 4.26 saved. The expected values were copied
//! from the layout's XML files.

use jmri_records::{
    Car, Place, RollingStock, Track, TrackType, TrainStatus, read_cars, read_locations,
};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/techline.jmri/operations/OperationsLocationRoster.xml");
const CARS: &[u8] = include_bytes!("layouts/techline.jmri/operations/OperationsCarRoster.xml");

#[test]
fn every_location_and_track_is_read() {
    let locations = read_locations(LOCATIONS).unwrap();
    assert_eq!(locations.len(), 20);
    let track_count: usize = locations.iter().map(|location| location.tracks.len()).sum();
    assert_eq!(track_count, 63);
}

#[test]
fn a_location_has_its_comment_and_tracks_in_order() {
    let locations = read_locations(LOCATIONS).unwrap();
    let yard = &locations[0];
    assert_eq!(yard.id, "1");
    assert_eq!(yard.name, "Cranwich Yard");
    assert_eq!(
        yard.comment,
        "A freight yard just north of Cranwich Central. Has a 4-line freight ladder, \
         a 3-line coach yard, and integral spur for Gibster Ice Co."
    );
    let track_ids: Vec<&str> = yard.tracks.iter().map(|track| track.id.as_str()).collect();
    assert_eq!(
        track_ids,
        ["1s2", "1s3", "1s4", "1s5", "1s6", "1s7", "1s8", "1s9"]
    );
}

#[test]
fn a_track_with_both_track_type_and_loc_type_is_read() {
    let locations = read_locations(LOCATIONS).unwrap();
    let ice_company = Track {
        id: "1s6".to_owned(),
        name: "Gibster Ice Co.".to_owned(),
        track_type: Some(TrackType::Spur),
        length: Some(136),
    };
    assert_eq!(locations[0].tracks[4], ice_company);
    assert_eq!(
        locations[0].tracks[5].track_type,
        Some(TrackType::Interchange)
    );
}

#[test]
fn every_car_is_read_in_order() {
    let list = read_cars(CARS).unwrap();
    let keys: Vec<String> = list.entries.iter().map(|car| car.common.key()).collect();
    assert_eq!(
        keys,
        [
            "AA1683", "AFK1234", "AFK1235", "ATSF6857", "ATSF6858", "CP7485", "HIL6574",
            "MILW6245", "SP4522", "TI1598", "TI4587", "TI4588", "TML7544", "TML7545",
        ]
    );
    assert_eq!(list.duplicates, []);
}

#[test]
fn a_car_assigned_to_a_train_is_where_it_stands_not_where_it_is_going() {
    let list = read_cars(CARS).unwrap();
    let expected = Car {
        common: RollingStock {
            road_name: "AA".to_owned(),
            road_number: "1683".to_owned(),
            type_name: "Boxcar".to_owned(),
            length: Some(14),
            color: "Blue".to_owned(),
            built: String::new(),
            owner: String::new(),
            comment: String::new(),
            place: Some(Place {
                location_id: "1".to_owned(),
                track_id: Some("1s2".to_owned()),
            }),
            location_unknown: false,
            out_of_service: false,
        },
        train: TrainStatus {
            train_id: Some("1".to_owned()),
            train_name: "Test Train".to_owned(),
            destination_id: Some("6".to_owned()),
            destination_track_id: Some("6s1".to_owned()),
        },
        weight: "2".to_owned(),
        load: "L".to_owned(),
        kernel: String::new(),
    };
    assert_eq!(list.entries[0], expected);
}

#[test]
fn every_car_stands_on_a_track_of_its_location() {
    let locations = read_locations(LOCATIONS).unwrap();
    let list = read_cars(CARS).unwrap();

    for car in &list.entries {
        let place = car.common.place.as_ref().unwrap();
        let location = locations
            .iter()
            .find(|location| location.id == place.location_id)
            .unwrap();
        assert!(
            location
                .tracks
                .iter()
                .any(|track| Some(&track.id) == place.track_id.as_ref()),
            "{} is on no track of {}",
            car.common.key(),
            location.name
        );
    }
}
