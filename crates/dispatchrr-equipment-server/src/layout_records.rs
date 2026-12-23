//! Turns the cars, locomotives, and locations of a
//! [JMRI](https://www.jmri.org/) profile into records for
//! `dispatchrr-equipment`. `docs/reference/jmri-inventory-files.md` describes
//! JMRI's files.

use std::collections::HashMap;

use dispatchrr_equipment::{
    EquipmentType, ItemEntry, Place, PlaceLookup, SuggestedCodes, suggest_codes,
};
use jmri_records::{Car, Location, Locomotive, RollingStock, RosterEntry};

use crate::to_records;

/// What JMRI has on record for a layout.
#[derive(Debug, Clone, Copy)]
pub struct LayoutRecords<'a> {
    /// The locations and their tracks.
    pub locations: &'a [Location],
    /// The cars in Operations.
    pub cars: &'a [Car],
    /// The locomotives in Operations.
    pub locomotives: &'a [Locomotive],
    /// The locomotives in the roster.
    pub roster: &'a [RosterEntry],
}

impl<'a> LayoutRecords<'a> {
    /// Suggests where this layout keeps its label codes and how it numbers
    /// copies of the same car. A person has to confirm both suggestions before
    /// we use them.
    pub fn suggest_codes(&self) -> SuggestedCodes {
        suggest_codes(&self.item_entries(), &PlaceLookup::new(&self.places()))
    }

    /// Turns each location into a place. The tracks at that location become
    /// places inside it.
    pub fn places(&self) -> Vec<Place> {
        to_records::places(self.locations)
    }

    /// Returns all the cars and then all the locomotives in Operations. A
    /// locomotive that is only in the roster is left out.
    pub fn item_entries(&self) -> Vec<ItemEntry<'a>> {
        self.placed_items().iter().map(PlacedItem::entry).collect()
    }

    pub(crate) fn placed_items(&self) -> Vec<PlacedItem<'a>> {
        let locations: HashMap<_, _> = self
            .locations
            .iter()
            .map(|location| (location.id.as_str(), location))
            .collect();
        let cars = self.cars.iter();
        let cars = cars.map(|item| (&item.common, EquipmentType::Car));
        let locomotives = self.locomotives.iter();
        let locomotives = locomotives.map(|item| (&item.common, EquipmentType::Locomotive));
        cars.chain(locomotives)
            .map(|(record, equipment)| place_item(record, equipment, &locations))
            .collect()
    }
}

// JMRI ignores a location ID that matches no location. It also ignores a track
// ID that the location doesn't have.
fn place_item<'a>(
    record: &'a RollingStock,
    equipment: EquipmentType,
    locations: &HashMap<&str, &'a Location>,
) -> PlacedItem<'a> {
    let location_id = record.location_id.as_deref();
    let location = location_id.and_then(|id| locations.get(id)).copied();
    let mut tracks = location.into_iter().flat_map(|location| &location.tracks);
    let track = tracks.find(|track| Some(&track.id) == record.track_id.as_ref());

    let track_id = track.map(|track| track.id.as_str());
    let location_id = location.map(|location| location.id.as_str());

    PlacedItem {
        record,
        equipment,
        place: track_id.or(location_id),
    }
}

// A car or locomotive with the key of its place. We use the track as the place.
// If the item is not on a track, we use the location.
pub(crate) struct PlacedItem<'a> {
    pub(crate) record: &'a RollingStock,
    pub(crate) equipment: EquipmentType,
    pub(crate) place: Option<&'a str>,
}

impl<'a> PlacedItem<'a> {
    pub(crate) fn entry(&self) -> ItemEntry<'a> {
        ItemEntry {
            place: self.place,
            road_number: &self.record.road_number,
            comment: &self.record.comment,
        }
    }
}
