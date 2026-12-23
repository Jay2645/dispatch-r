//! Turns the cars and locomotives of a [JMRI](https://www.jmri.org/) profile
//! into the entries that `dispatchrr-equipment` works with.
//! `docs/reference/jmri-inventory-files.md` describes JMRI's files.

use std::collections::HashMap;

use dispatchrr_equipment::{ItemEntry, SuggestedCodes, suggest_codes};
use model_railroad_records::{Car, Location, Locomotive, RollingStock};

/// What JMRI has on record for a layout.
#[derive(Debug, Clone, Copy)]
pub struct LayoutRecords<'a> {
    /// The locations and their tracks.
    pub locations: &'a [Location],
    /// The cars in Operations.
    pub cars: &'a [Car],
    /// The locomotives in Operations.
    pub locomotives: &'a [Locomotive],
}

impl<'a> LayoutRecords<'a> {
    /// Suggests where this layout keeps its label codes and how it numbers
    /// copies of the same car. A person has to confirm both suggestions before
    /// we use them.
    pub fn suggest_codes(&self) -> SuggestedCodes {
        suggest_codes(&self.item_entries())
    }

    /// Returns all the cars and then all the locomotives.
    pub fn item_entries(&self) -> Vec<ItemEntry<'a>> {
        let locations: HashMap<_, _> = self
            .locations
            .iter()
            .map(|location| (location.id.as_str(), location))
            .collect();
        let cars = self.cars.iter().map(|car| &car.common);
        let locomotives = self.locomotives.iter().map(|locomotive| &locomotive.common);
        cars.chain(locomotives)
            .map(|record| item_entry(record, &locations))
            .collect()
    }
}

// JMRI ignores a location ID that matches no location. It also ignores a track
// ID that the location doesn't have.
fn item_entry<'a>(
    record: &'a RollingStock,
    locations: &HashMap<&str, &'a Location>,
) -> ItemEntry<'a> {
    let location_id = record.location_id.as_deref();
    let location = location_id.and_then(|id| locations.get(id)).copied();
    let mut tracks = location.into_iter().flat_map(|location| &location.tracks);
    let track = tracks.find(|track| Some(&track.id) == record.track_id.as_ref());

    ItemEntry {
        location: location.map(|location| location.id.as_str()),
        track: track.map(|track| track.id.as_str()),
        road_number: &record.road_number,
        comment: &record.comment,
    }
}
