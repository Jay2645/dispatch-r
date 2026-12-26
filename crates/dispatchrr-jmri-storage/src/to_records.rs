//! Turns the locations, tracks, cars, and locomotives of a
//! [JMRI](https://www.jmri.org/) layout into records for
//! `dispatchrr-equipment`.

use std::collections::HashMap;
use std::iter;

use crate::type_names::{car_type, locomotive_type};
use dispatchrr_equipment::{
    CommonDetails, CommonType, DccRecord, EquipmentRecord, ModelDetails, Place, TrackType,
};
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
/// can be. If the locations file cannot be read, pass `None`. Each car then
/// keeps its saved place. Someone may have deleted that place since.
pub fn car_records(cars: &[Car], locations: Option<&[Location]>) -> Vec<EquipmentRecord> {
    let cars = cars.iter().map(|car| JmriEquipment {
        common: &car.common,
        common_type: car_type(&car.common.type_name),
        model: "",
    });
    equipment(cars, locations)
}

/// Turns each locomotive in Operations into a record. `locations` holds the
/// places where the locomotives can be. See [`car_records`] for when to pass
/// `None`.
pub fn locomotive_records(
    locomotives: &[Locomotive],
    locations: Option<&[Location]>,
) -> Vec<EquipmentRecord> {
    let locomotives = locomotives.iter().map(|locomotive| JmriEquipment {
        common: &locomotive.common,
        common_type: locomotive_type(&locomotive.common.type_name),
        model: &locomotive.model,
    });
    equipment(locomotives, locations)
}

// Holds a car or a locomotive. The text in `model` is empty for a car.
struct JmriEquipment<'a> {
    common: &'a RollingStock,
    common_type: Option<CommonType>,
    model: &'a str,
}

fn equipment<'a>(
    items: impl Iterator<Item = JmriEquipment<'a>>,
    locations: Option<&'a [Location]>,
) -> Vec<EquipmentRecord> {
    let locations = locations.map(|locations| {
        let locations = locations.iter();
        locations
            .map(|location| (location.id.as_str(), location))
            .collect()
    });
    items
        .map(|item| equipment_record(&item, locations.as_ref()))
        .collect()
}

fn equipment_record(
    equipment: &JmriEquipment<'_>,
    locations: Option<&HashMap<&str, &Location>>,
) -> EquipmentRecord {
    let item = equipment.common;

    EquipmentRecord {
        key: item.key(),
        // JMRI does not record which roster entry a car or locomotive uses.
        dcc_key: None,
        place: place_key(item, locations),
        details: ModelDetails {
            common: CommonDetails {
                road_name: item.road_name.clone(),
                full_road_number: item.road_number.clone(),
                model: equipment.model.to_owned(),
                owner: item.owner.clone(),
                comment: item.comment.clone(),
            },
            type_name: item.type_name.clone(),
            common_type: equipment.common_type,
            location_unknown: item.location_unknown,
            out_of_service: item.out_of_service,
            color: item.color.clone(),
        },
    }
}

// JMRI saves a location ID and a track ID for each car and locomotive. JMRI
// ignores an ID if someone deleted that location or track. JMRI also ignores
// the track ID if that track is at a different location.
//
// If we could not read the locations, we cannot tell if someone deleted one. We
// can still compare the two IDs. In JMRI, track `12s1` is at location `12`. If
// a car's track ID does not match its location ID in this way, we ignore the
// track.
fn place_key(item: &RollingStock, locations: Option<&HashMap<&str, &Location>>) -> Option<String> {
    let Some(locations) = locations else {
        let place = item.place.as_ref()?;
        let location = &place.location_id;
        let track = place.track_id.as_ref().filter(|track| {
            let rest = track.strip_prefix(location.as_str());
            rest.is_some_and(|rest| rest.starts_with('s'))
        });
        return Some(track.unwrap_or(location).clone());
    };

    let place = item.place.as_ref()?;
    let location = locations.get(place.location_id.as_str())?;
    let mut tracks = location.tracks.iter();
    let track = tracks.find(|track| Some(&track.id) == place.track_id.as_ref());
    Some(track.map_or(&location.id, |track| &track.id).clone())
}

/// Turns each roster entry into a record.
pub fn dcc_records(roster: &[RosterEntry]) -> Vec<DccRecord> {
    let records = roster.iter().map(|entry| DccRecord {
        key: entry.id.clone(),
        common: CommonDetails {
            road_name: entry.road_name.clone(),
            full_road_number: entry.road_number.clone(),
            model: entry.model.clone(),
            owner: entry.owner.clone(),
            comment: entry.comment.clone(),
        },
    });
    records.collect()
}
