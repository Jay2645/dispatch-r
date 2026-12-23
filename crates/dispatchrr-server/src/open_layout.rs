//! Opens a layout through a storage module and keeps the records of the layout.
//! Call [`OpenLayout::refresh`] to read the layout. Call it again to pick up
//! changes. This module never writes to the layout's folder.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dispatchrr_equipment::{
    Answer, DccRecord, EquipmentFolders, EquipmentRecord, EquipmentStorage, InventoryItem,
    LayoutFiles, LayoutSettings, Place, Reason,
};
use dispatchrr_equipment_server::InventoryRecords;
use dispatchrr_server_shell::last_good_copy::LastGoodCopy;
use dispatchrr_server_shell::layout_access::LayoutAccess;

// Lets a storage module read the files that the server shell opens.
struct OpenedFiles<'a>(&'a LayoutAccess);

impl LayoutFiles for OpenedFiles<'_> {
    fn layout_folder(&self) -> &Path {
        self.0.layout_folder()
    }

    fn read(&self, file: &Path) -> Answer<Vec<u8>> {
        self.0.read(file).map_err(|error| Arc::new(error) as Reason)
    }

    fn list(&self, folder: &Path) -> Answer<Vec<PathBuf>> {
        self.0
            .list(folder)
            .map_err(|error| Arc::new(error) as Reason)
    }
}

/// One of the layout's folders is missing. If the folder is on another drive,
/// check that the drive is connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingFolder(pub PathBuf);

impl fmt::Display for MissingFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} is missing. Its drive may not be connected",
            self.0.display()
        )
    }
}

impl Error for MissingFolder {}

// Records why a folder could not be read during a refresh. A storage module can
// return `Ok(None)` for a folder on a drive that is not connected. With the
// reason saved here, the server can report an error instead of showing an empty
// layout.
struct FailedFolders {
    opened_folder: Option<Reason>,
    other_folders: BTreeMap<PathBuf, Reason>,
}

impl FailedFolders {
    // Checks the layout's folder and each folder that the storage module named.
    fn find(access: &LayoutAccess, named: &BTreeSet<PathBuf>) -> Self {
        let failed = named
            .iter()
            .filter_map(|folder| Some((folder.clone(), problem(access, folder)?)));

        FailedFolders {
            opened_folder: problem(access, access.layout_folder()),
            other_folders: failed.collect(),
        }
    }

    // Returns `result` if both `folder` and the layout's folder could be read.
    // If one of them could not be read, returns the reason as an error.
    fn result<T>(&self, folder: Option<&Path>, result: Answer<T>) -> Answer<T> {
        if let Some(reason) = &self.opened_folder {
            return Err(Arc::clone(reason));
        }

        let reason = folder.and_then(|folder| self.other_folders.get(folder));

        match reason {
            Some(reason) => Err(Arc::clone(reason)),
            None => result,
        }
    }
}

// Returns the reason if the folder is missing or cannot be read.
fn problem(access: &LayoutAccess, folder: &Path) -> Option<Reason> {
    match access.list(folder) {
        Ok(Some(_)) => None,
        Ok(None) => Some(Arc::new(MissingFolder(folder.to_owned()))),
        Err(error) => Some(Arc::new(error)),
    }
}

// The folders that the storage module named. A folder that holds several types
// of record is listed once.
fn named_folders(folders: &EquipmentFolders) -> BTreeSet<PathBuf> {
    let named = [
        &folders.places,
        &folders.cars,
        &folders.locomotives,
        &folders.dcc,
    ];
    named.into_iter().flatten().cloned().collect()
}

/// The types of record in a layout. Each type is read separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecordType {
    /// The places on the layout.
    Places,
    /// Every car, including cabooses and passenger cars.
    Cars,
    /// The equipment records of the locomotives.
    Locomotives,
    /// The DCC records of the cars and locomotives.
    Dcc,
}

/// The places, cars, locomotives, and DCC records of a layout. If one type of
/// record cannot be read, the layout keeps the copy from the last successful
/// read.
#[derive(Debug)]
pub struct OpenLayout {
    storage: Box<dyn EquipmentStorage>,
    access: LayoutAccess,
    places: LastGoodCopy<Vec<Place>>,
    cars: LastGoodCopy<Vec<EquipmentRecord>>,
    locomotives: LastGoodCopy<Vec<EquipmentRecord>>,
    dcc: LastGoodCopy<Vec<DccRecord>>,
}

impl OpenLayout {
    /// Sets up a layout without reading it. `storage` is the storage module for
    /// the layout's program. For `had_types`, pass the set that
    /// [`had_types`](Self::had_types) gave before Dispatch-R was last closed.
    // TODO: have the server program save this set and load it at the next
    // start. The set belongs with the files of the install. If the set were in
    // the layout's folder, a missing drive would hide the set too.
    pub fn new(
        storage: Box<dyn EquipmentStorage>,
        access: LayoutAccess,
        had_types: &BTreeSet<RecordType>,
    ) -> Self {
        OpenLayout {
            storage,
            access,
            places: LastGoodCopy::new(had_types.contains(&RecordType::Places)),
            cars: LastGoodCopy::new(had_types.contains(&RecordType::Cars)),
            locomotives: LastGoodCopy::new(had_types.contains(&RecordType::Locomotives)),
            dcc: LastGoodCopy::new(had_types.contains(&RecordType::Dcc)),
        }
    }

    /// Reads the records once. If one type of record cannot be read, that type
    /// gets an error. If the layout's folder cannot be read, every type gets an
    /// error.
    pub fn refresh(&mut self) {
        // At first, the storage module can open only the folder that the person
        // opened. It reads the settings there and names the layout's other
        // folders. Then it can open those folders too.
        self.access.set_other_folders(vec![]);
        let folders = self.storage.folders(&OpenedFiles(&self.access));
        let named = named_folders(&folders);
        self.access
            .set_other_folders(named.iter().cloned().collect());

        let failed = FailedFolders::find(&self.access, &named);
        let results = self.storage.read(&OpenedFiles(&self.access));
        let places = folders.places.as_deref();
        self.places
            .update(places, failed.result(places, results.places));
        let cars = folders.cars.as_deref();
        self.cars.update(cars, failed.result(cars, results.cars));
        let locomotives = folders.locomotives.as_deref();
        let locomotive_result = failed.result(locomotives, results.locomotives);
        self.locomotives.update(locomotives, locomotive_result);
        let dcc = folders.dcc.as_deref();
        self.dcc.update(dcc, failed.result(dcc, results.dcc));
    }

    /// Lists the cars and locomotives. Pass `None` if nobody has confirmed the
    /// settings yet. Returns `None` until the places, cars, and locomotives
    /// have been read. The DCC records are left out until they have been read.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Option<Vec<InventoryItem>> {
        let records = InventoryRecords {
            places: self.places.contents()?.clone(),
            cars: self.cars.contents()?.clone(),
            locomotives: self.locomotives.contents()?.clone(),
            dcc: self.dcc.contents().cloned().unwrap_or_default(),
            dcc_was_read: self.dcc.error().is_none(),
        };
        Some(records.items(settings))
    }

    /// The types of record that this layout has now or had before. Save the set
    /// after each [`refresh`](Self::refresh). Without the set, a missing drive
    /// can look like a layout with no records after a restart.
    pub fn had_types(&self) -> BTreeSet<RecordType> {
        let types = [
            (RecordType::Places, self.places.had_records()),
            (RecordType::Cars, self.cars.had_records()),
            (RecordType::Locomotives, self.locomotives.had_records()),
            (RecordType::Dcc, self.dcc.had_records()),
        ];
        let had = types.into_iter().filter(|(_, had_records)| *had_records);
        had.map(|(record_type, _)| record_type).collect()
    }

    /// The places on the layout.
    pub fn places(&self) -> &LastGoodCopy<Vec<Place>> {
        &self.places
    }

    /// Every car, including cabooses and passenger cars.
    pub fn cars(&self) -> &LastGoodCopy<Vec<EquipmentRecord>> {
        &self.cars
    }

    /// The equipment records of the locomotives.
    pub fn locomotives(&self) -> &LastGoodCopy<Vec<EquipmentRecord>> {
        &self.locomotives
    }

    /// The DCC records of the cars and locomotives.
    pub fn dcc(&self) -> &LastGoodCopy<Vec<DccRecord>> {
        &self.dcc
    }
}
