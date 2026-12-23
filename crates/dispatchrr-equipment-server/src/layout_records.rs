//! Turns the cars, locomotives, and locations of a
//! [JMRI](https://www.jmri.org/) profile into records for
//! `dispatchrr-equipment`. `docs/reference/jmri-inventory-files.md` describes
//! JMRI's files.

use dispatchrr_equipment::{
    DccRecord, EquipmentRecord, InventoryItem, ItemEntry, LayoutSettings, LocomotiveRecord, Place,
    PlaceLookup, SuggestedCodes, suggest_codes,
};
use jmri_records::{Car, Location, Locomotive, RosterEntry};

use crate::{InventoryRecords, to_records};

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
    /// Lists the cars and locomotives. See [`InventoryRecords::items`].
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Vec<InventoryItem> {
        let records = InventoryRecords {
            places: self.places(),
            cars: self.car_records(),
            locomotives: self.locomotive_records(),
            dcc: self.dcc_records(),
            // We can always pass `true` here. This value only matters if a
            // locomotive has a DCC key. Locomotives in Operations never have
            // one.
            dcc_was_read: true,
        };
        records.items(settings)
    }

    /// Suggests where this layout keeps its label codes and how it numbers
    /// copies of the same car. A person has to confirm both suggestions before
    /// we use them.
    pub fn suggest_codes(&self) -> SuggestedCodes {
        let cars = self.car_records();
        let locomotives = self.locomotive_records();
        let locomotives = locomotives.iter().map(|locomotive| &locomotive.equipment);
        let items = cars.iter().chain(locomotives).map(ItemEntry::from);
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

    /// Turns each locomotive in Operations into a record. JMRI does not record
    /// which roster entry a locomotive in Operations uses, so the DCC key is
    /// always `None`.
    pub fn locomotive_records(&self) -> Vec<LocomotiveRecord> {
        let locomotives = self.locomotives.iter();
        let locomotives = locomotives.map(|locomotive| &locomotive.common);
        let records = to_records::equipment(locomotives, self.locations);
        let records = records.into_iter().map(|equipment| LocomotiveRecord {
            equipment,
            dcc_key: None,
        });
        records.collect()
    }

    /// Turns each locomotive in the roster into a record.
    pub fn dcc_records(&self) -> Vec<DccRecord> {
        to_records::dcc(self.roster)
    }
}
