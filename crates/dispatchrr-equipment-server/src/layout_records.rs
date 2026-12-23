//! Turns the cars, locomotives, and locations of a
//! [JMRI](https://www.jmri.org/) profile into records for
//! `dispatchrr-equipment`. `docs/reference/jmri-inventory-files.md` describes
//! JMRI's files.

use dispatchrr_equipment::{
    DccRecord, EquipmentRecord, ItemEntry, Place, PlaceLookup, SuggestedCodes, suggest_codes,
};
use jmri_records::{Car, Location, Locomotive, RosterEntry};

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

impl LayoutRecords<'_> {
    /// Suggests where this layout keeps its label codes and how it numbers
    /// copies of the same car. A person has to confirm both suggestions before
    /// we use them.
    pub fn suggest_codes(&self) -> SuggestedCodes {
        let cars = self.car_records();
        let locomotives = self.locomotive_records();
        let items = cars.iter().chain(&locomotives).map(ItemEntry::from);
        let items: Vec<_> = items.collect();
        suggest_codes(&items, &PlaceLookup::new(&self.places()))
    }

    /// Turns each location into a place. The tracks at that location become
    /// places inside it.
    pub fn places(&self) -> Vec<Place> {
        to_records::places(self.locations)
    }

    /// Turns each car into a record.
    pub fn car_records(&self) -> Vec<EquipmentRecord> {
        let cars = self.cars.iter().map(|car| &car.common);
        to_records::equipment(cars, self.locations)
    }

    /// Turns each locomotive in Operations into a record.
    pub fn locomotive_records(&self) -> Vec<EquipmentRecord> {
        let locomotives = self.locomotives.iter();
        let locomotives = locomotives.map(|locomotive| &locomotive.common);
        to_records::equipment(locomotives, self.locations)
    }

    /// Turns each locomotive in the roster into a record.
    pub fn dcc_records(&self) -> Vec<DccRecord> {
        to_records::dcc(self.roster)
    }
}
