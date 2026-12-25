//! Opens a [JMRI](https://www.jmri.org/) layout and keeps the contents of its
//! files. Call [`OpenLayout::refresh`] to read the files. Call it again to pick
//! up changes. This module never writes to the layout's folder.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dispatchrr_equipment::{
    EquipmentFolders, EquipmentStorage, InventoryItem, LayoutFiles, LayoutSettings, ReadError,
    ReadResult,
};
use dispatchrr_equipment_server::InventoryRecords;
use dispatchrr_jmri_storage::{JmriStorage, car_records, dcc_records, locomotive_records, places};
use dispatchrr_server_shell::last_good_copy::LastGoodCopy;
use dispatchrr_server_shell::layout_access::LayoutAccess;
use jmri_records::{
    Car, Location, Locomotive, RollingStockList, RosterEntry, read_cars, read_locations,
    read_locomotives, read_roster,
};

// Lets a storage module read the files that the server shell opens.
struct OpenedFiles<'a>(&'a LayoutAccess);

impl LayoutFiles for OpenedFiles<'_> {
    fn layout_folder(&self) -> &Path {
        self.0.layout_folder()
    }

    fn read(&self, file: &Path) -> ReadResult<Vec<u8>> {
        self.0
            .read(file)
            .map_err(|error| Arc::new(error) as ReadError)
    }

    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>> {
        self.0
            .list(folder)
            .map_err(|error| Arc::new(error) as ReadError)
    }
}

// Lists each folder that the storage module named, without duplicates.
fn named_folders(folders: &EquipmentFolders) -> BTreeSet<PathBuf> {
    let named = [
        &folders.places,
        &folders.cars,
        &folders.locomotives,
        &folders.dcc,
    ];
    named.into_iter().flatten().cloned().collect()
}

/// The locations, cars, locomotives, and roster of a layout. If a file cannot
/// be read, we keep what we read from it before.
#[derive(Debug)]
pub struct OpenLayout {
    storage: JmriStorage,
    access: LayoutAccess,
    error: Option<ReadError>,
    roster_error: Option<ReadError>,
    locations: LastGoodCopy<Vec<Location>>,
    cars: LastGoodCopy<RollingStockList<Car>>,
    locomotives: LastGoodCopy<RollingStockList<Locomotive>>,
    roster: LastGoodCopy<Vec<RosterEntry>>,
}

impl OpenLayout {
    /// Sets up a layout without reading it. Call [`refresh`](Self::refresh) to
    /// read its files.
    pub fn new(storage: JmriStorage, access: LayoutAccess) -> Self {
        OpenLayout {
            storage,
            access,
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
        // At first, the storage module can open only the folder that the person
        // opened. It reads the settings there and names the layout's other
        // folders. Then it can open those folders too.
        self.access.set_other_folders(vec![]);
        let folders = self.storage.folders(&OpenedFiles(&self.access));
        self.access
            .set_other_folders(named_folders(&folders).into_iter().collect());

        let files = match self.storage.find_files(&OpenedFiles(&self.access)) {
            Ok(files) => files,
            Err(error) => {
                self.error = Some(error);
                self.roster_error = None;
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
            cars: car_records(&self.cars.contents()?.entries, Some(locations)),
            locomotives: locomotive_records(&self.locomotives.contents()?.entries, Some(locations)),
            dcc: roster.map(|roster| dcc_records(roster)),
            // Some programs save a key with a car or locomotive to link it to
            // its DCC record. The Operations files in JMRI do not have these
            // keys. If there is no key, `dcc_was_read` has no effect.
            dcc_was_read: true,
        };
        Some(records.items(settings))
    }

    /// The reason the last refresh could not find the layout's files, or `None`
    /// if it found them.
    pub fn error(&self) -> Option<&ReadError> {
        self.error.as_ref()
    }

    /// The reason the roster's folder could not be found or read. The earlier
    /// roster stays until the folder can be read again.
    pub fn roster_error(&self) -> Option<&ReadError> {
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
