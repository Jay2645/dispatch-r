//! Reads the layout in `tests/layouts/techline.jmri`, which JMRI 4.26 saved.
//! The expected values were read from the file itself.

use model_railroad_records::{Track, TrackType, read_locations};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/techline.jmri/operations/OperationsLocationRoster.xml");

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
