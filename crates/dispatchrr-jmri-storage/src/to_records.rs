//! Turns the locations, tracks, cars, and locomotives of a
//! [JMRI](https://www.jmri.org/) layout into records for
//! `dispatchrr-equipment`.

use std::collections::HashMap;
use std::iter;

use dispatchrr_equipment::{DccRecord, EquipmentRecord, Place, TrackType};
use jmri_records::{Car, Location, Locomotive, RollingStock, RosterEntry, Track};

/// Turns each location into a place. The tracks at that location become places
/// inside it.
pub fn places(locations: &[Location]) -> Vec<Place> {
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

/// Turns each car into a record. `locations` holds the places where the cars
/// can be. If the locations could not be read, pass `None`. Each record then
/// gets the track or location that JMRI saved for the car.
pub fn car_records(cars: &[Car], locations: Option<&[Location]>) -> Vec<EquipmentRecord> {
    equipment(cars.iter().map(|car| &car.common), locations)
}

/// Turns each locomotive in Operations into a record. `locations` holds the
/// places where the locomotives can be. See [`car_records`] for when to pass
/// `None`.
pub fn locomotive_records(
    locomotives: &[Locomotive],
    locations: Option<&[Location]>,
) -> Vec<EquipmentRecord> {
    let locomotives = locomotives.iter().map(|locomotive| &locomotive.common);
    equipment(locomotives, locations)
}

fn equipment<'a>(
    items: impl Iterator<Item = &'a RollingStock>,
    locations: Option<&'a [Location]>,
) -> Vec<EquipmentRecord> {
    let by_id = |locations: &'a [Location]| -> HashMap<_, _> {
        let locations = locations.iter();
        locations
            .map(|location| (location.id.as_str(), location))
            .collect()
    };
    let locations = locations.map(by_id);
    items
        .map(|item| equipment_record(item, locations.as_ref()))
        .collect()
}

fn equipment_record(
    item: &RollingStock,
    locations: Option<&HashMap<&str, &Location>>,
) -> EquipmentRecord {
    EquipmentRecord {
        key: item.key(),
        road_name: item.road_name.clone(),
        road_number: item.road_number.clone(),
        type_name: item.type_name.clone(),
        // JMRI does not record which roster entry a car or locomotive uses.
        dcc_key: None,
        place: place_key(item, locations),
        location_unknown: item.location_unknown,
        out_of_service: item.out_of_service,
        owner: item.owner.clone(),
        color: item.color.clone(),
        comment: item.comment.clone(),
    }
}

// JMRI saves a location ID and a track ID for each car and locomotive. JMRI
// ignores an ID if someone deleted that location or track. JMRI also ignores
// the track ID if that track is at a different location.
fn place_key(item: &RollingStock, locations: Option<&HashMap<&str, &Location>>) -> Option<String> {
    let Some(locations) = locations else {
        return item.track_id.clone().or_else(|| item.location_id.clone());
    };

    let location = locations.get(item.location_id.as_deref()?)?;
    let mut tracks = location.tracks.iter();
    let track = tracks.find(|track| Some(&track.id) == item.track_id.as_ref());
    Some(track.map_or(&location.id, |track| &track.id).clone())
}

/// Turns each roster entry into a record.
pub fn dcc_records(roster: &[RosterEntry]) -> Vec<DccRecord> {
    let records = roster.iter().map(|entry| DccRecord {
        key: entry.id.clone(),
        road_name: entry.road_name.clone(),
        road_number: entry.road_number.clone(),
        owner: entry.owner.clone(),
        comment: entry.comment.clone(),
    });
    records.collect()
}
