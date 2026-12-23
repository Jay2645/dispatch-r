//! Lists the cars and locomotives of a [JMRI](https://www.jmri.org/) profile.

use dispatchrr_equipment::{InventoryItem, LayoutSettings};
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
}
