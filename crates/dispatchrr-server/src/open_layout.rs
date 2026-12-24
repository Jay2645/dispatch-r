//! Opens a [JMRI](https://www.jmri.org/) layout and keeps the contents of its
//! files. Call [`OpenLayout::refresh`] to read the files. Call it again to pick
//! up changes. This module never writes to the layout's folder.

use dispatchrr_equipment::{InventoryItem, LayoutSettings};
use dispatchrr_equipment_server::InventoryRecords;
use dispatchrr_jmri_storage::{car_records, dcc_records, locomotive_records, places};
use dispatchrr_server_shell::last_good_copy::LastGoodCopy;
use dispatchrr_server_shell::layout_folder::{LayoutFolder, LayoutFolderError};
use jmri_records::{
    Car, Location, Locomotive, RollingStockList, RosterEntry, read_cars, read_locations,
    read_locomotives, read_roster,
};

/// The locations, cars, locomotives, and roster of a layout. If a file cannot
/// be read, we keep what we read from it before.
#[derive(Debug)]
pub struct OpenLayout {
    folder: LayoutFolder,
    error: Option<LayoutFolderError>,
    roster_error: Option<LayoutFolderError>,
    locations: LastGoodCopy<Vec<Location>>,
    cars: LastGoodCopy<RollingStockList<Car>>,
    locomotives: LastGoodCopy<RollingStockList<Locomotive>>,
    roster: LastGoodCopy<Vec<RosterEntry>>,
}

impl OpenLayout {
    /// Sets up a layout without reading it. Call [`refresh`](Self::refresh) to
    /// read its files.
    pub fn new(folder: LayoutFolder) -> Self {
        OpenLayout {
            folder,
            error: None,
            roster_error: None,
            locations: LastGoodCopy::default(),
            cars: LastGoodCopy::default(),
            locomotives: LastGoodCopy::default(),
            roster: LastGoodCopy::default(),
        }
    }

    /// Finds the layout's files and reads each one once. If the files cannot be
    /// found, [`error`](Self::error) gives the reason and the earlier contents
    /// stay. If one file cannot be read, look at the error for that file.
    // TODO: Save that the layout had cars or locomotives. After a restart, a
    // drive that is not connected can look like a layout without any files.
    pub fn refresh(&mut self) {
        let files = match self.folder.find_files() {
            Ok(files) => files,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };

        self.error = None;
        self.locations.read(&files.locations, read_locations);
        self.cars.read(&files.cars, read_cars);
        self.locomotives.read(&files.locomotives, read_locomotives);

        match files.roster {
            Err(error) => self.roster_error = Some(error),
            Ok(path) => {
                self.roster_error = None;
                self.roster.read(&path, read_roster);
            }
        }
    }

    /// Lists the cars and locomotives. Pass `None` if nobody has confirmed the
    /// settings yet. Returns `None` until the three Operations files have been
    /// read. Until the roster has been read, its locomotives are left out.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Option<Vec<InventoryItem>> {
        let locations = self.locations.contents()?;
        let roster = self.roster.contents();
        let records = InventoryRecords {
            places: places(locations),
            cars: car_records(&self.cars.contents()?.entries, locations),
            locomotives: locomotive_records(&self.locomotives.contents()?.entries, locations),
            dcc: roster.map(|roster| dcc_records(roster)).unwrap_or_default(),
            // Some programs save a key with a car or locomotive to link it to
            // its DCC record. The Operations files in JMRI do not have these
            // keys. If there is no key, `dcc_was_read` has no effect.
            dcc_was_read: true,
        };
        Some(records.items(settings))
    }

    /// The reason the last refresh could not find the layout's files, or `None`
    /// if it found them.
    pub fn error(&self) -> Option<&LayoutFolderError> {
        self.error.as_ref()
    }

    /// The reason the roster's folder could not be found or read. The earlier
    /// roster stays until the folder can be read again.
    pub fn roster_error(&self) -> Option<&LayoutFolderError> {
        self.roster_error.as_ref()
    }

    /// The locations and their tracks.
    pub fn locations(&self) -> &LastGoodCopy<Vec<Location>> {
        &self.locations
    }

    /// The cars. The list also has the duplicates that JMRI drops.
    pub fn cars(&self) -> &LastGoodCopy<RollingStockList<Car>> {
        &self.cars
    }

    /// The locomotives in Operations. The list also has the duplicates that
    /// JMRI drops.
    pub fn locomotives(&self) -> &LastGoodCopy<RollingStockList<Locomotive>> {
        &self.locomotives
    }

    /// The roster entries.
    pub fn roster(&self) -> &LastGoodCopy<Vec<RosterEntry>> {
        &self.roster
    }
}
