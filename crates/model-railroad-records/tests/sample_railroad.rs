//! Reads the railroad in `tests/layouts/sample.jmri`, which JMRI saved. The
//! expected values come from `make_railroad.py`, the script in that folder that
//! gave them to JMRI.

use model_railroad_records::{Location, Track, TrackType, read_locations};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsLocationRoster.xml");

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
