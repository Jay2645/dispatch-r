//! Turns the locations and tracks of a [JMRI](https://www.jmri.org/) layout
//! into places for `dispatchrr-equipment`.

use std::iter;

use dispatchrr_equipment::{Place, TrackType};
use jmri_records::{Location, Track};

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
