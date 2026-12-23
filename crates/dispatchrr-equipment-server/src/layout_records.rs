//! Lists the cars and locomotives of a [JMRI](https://www.jmri.org/) profile.
//! Also suggests where the layout keeps its label codes.

use dispatchrr_equipment::{
    InventoryItem, ItemEntry, LayoutSettings, PlaceLookup, SuggestedCodes, suggest_codes,
};
use dispatchrr_jmri_storage::{car_records, dcc_records, locomotive_records, places};
use jmri_records::{Car, Location, Locomotive, RosterEntry};

use crate::InventoryRecords;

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
            places: places(self.locations),
            cars: car_records(self.cars, self.locations),
            locomotives: locomotive_records(self.locomotives, self.locations),
            dcc: dcc_records(self.roster),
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
        let cars = car_records(self.cars, self.locations);
        let locomotives = locomotive_records(self.locomotives, self.locations);
        let locomotives = locomotives.iter().map(|locomotive| &locomotive.equipment);
        let items = cars.iter().chain(locomotives).map(ItemEntry::from);
        let items: Vec<_> = items.collect();
        suggest_codes(&items, &PlaceLookup::new(&places(self.locations)))
    }
}
