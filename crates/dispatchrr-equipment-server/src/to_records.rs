//! Turns the locations, tracks, cars, and locomotives of a
//! [JMRI](https://www.jmri.org/) layout into records for
//! `dispatchrr-equipment`.

use std::collections::HashMap;
use std::iter;

use dispatchrr_equipment::{DccRecord, EquipmentRecord, Place, TrackType};
use jmri_records::{Location, RollingStock, RosterEntry, Track};

// JMRI has two levels of places. A location is at the top, and its tracks are
// inside it.
pub(crate) fn places(locations: &[Location]) -> Vec<Place> {
    let places = locations.iter().flat_map(|location| {
        let tracks = location.tracks.iter();
        let tracks = tracks.map(|track| track_place(track, &location.id));
        iter::once(location_place(location)).chain(tracks)
    });
    places.collect()
}

fn location_place(location: &Location) -> Place {
    Place {
        key: location.id.clone(),
        name: location.name.clone(),
        inside: None,
        track_type: None,
    }
}

fn track_place(track: &Track, location_id: &str) -> Place {
    Place {
        key: track.id.clone(),
        name: track.name.clone(),
        inside: Some(location_id.to_owned()),
        track_type: track.track_type.map(track_type),
    }
}

fn track_type(written: jmri_records::TrackType) -> TrackType {
    match written {
        jmri_records::TrackType::Spur => TrackType::Spur,
        jmri_records::TrackType::Yard => TrackType::Yard,
        jmri_records::TrackType::Interchange => TrackType::Interchange,
        jmri_records::TrackType::Staging => TrackType::Staging,
    }
}

pub(crate) fn equipment<'a>(
    items: impl Iterator<Item = &'a RollingStock>,
    locations: &[Location],
) -> Vec<EquipmentRecord> {
    let locations = locations.iter();
    let locations = locations.map(|location| (location.id.as_str(), location));
    let locations = locations.collect();
    items
        .map(|item| equipment_record(item, &locations))
        .collect()
}

fn equipment_record(item: &RollingStock, locations: &HashMap<&str, &Location>) -> EquipmentRecord {
    EquipmentRecord {
        key: item.key(),
        road_name: item.road_name.clone(),
        road_number: item.road_number.clone(),
        type_name: item.type_name.clone(),
        place: place_key(item, locations),
        location_unknown: item.location_unknown,
        out_of_service: item.out_of_service,
        owner: item.owner.clone(),
        color: item.color.clone(),
        comment: item.comment.clone(),
    }
}

// JMRI ignores the ID of a deleted location. JMRI also ignores a track ID if
// the car's location has no such track.
fn place_key(item: &RollingStock, locations: &HashMap<&str, &Location>) -> Option<String> {
    let location = locations.get(item.location_id.as_deref()?)?;
    let mut tracks = location.tracks.iter();
    let track = tracks.find(|track| Some(&track.id) == item.track_id.as_ref());
    Some(track.map_or(&location.id, |track| &track.id).clone())
}

pub(crate) fn dcc(roster: &[RosterEntry]) -> Vec<DccRecord> {
    let records = roster.iter().map(|entry| DccRecord {
        key: entry.id.clone(),
        road_name: entry.road_name.clone(),
        road_number: entry.road_number.clone(),
        owner: entry.owner.clone(),
        comment: entry.comment.clone(),
    });
    records.collect()
}
