//! Opens a layout through a storage module and keeps the records of the layout.
//! Call [`OpenLayout::refresh`] to read the layout. Call it again to pick up
//! changes. This module never writes to the layout's folder.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dispatchrr_equipment::{
    DccRecord, EquipmentFolders, EquipmentRecord, EquipmentStorage, InventoryItem, LayoutFiles,
    LayoutSettings, Place, ReadError, ReadResult,
};
use dispatchrr_equipment_server::InventoryRecords;
use dispatchrr_inventory::LayoutPart;
use dispatchrr_server_shell::last_good_copy::LastGoodCopy;
use dispatchrr_server_shell::layout_access::LayoutAccess;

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

// If a folder cannot be read during a refresh, we keep the reason here. A
// storage module can return `Ok(None)` for a folder on a drive that is not
// connected. The server then uses the reason to show an error. We check each
// folder before and after the read. During the read, a drive can go away or
// come back.
#[derive(Default)]
struct FailedFolders {
    opened_folder: Option<ReadError>,
    other_folders: BTreeMap<PathBuf, ReadError>,
}

impl FailedFolders {
    // Tries to read the layout's folder and each folder that the storage module
    // named. If a folder cannot be read, keeps the reason. If the folder
    // already failed a check, the first reason stays.
    fn check(&mut self, access: &LayoutAccess, named: &BTreeSet<PathBuf>) {
        if self.opened_folder.is_none() {
            self.opened_folder = problem(access, access.layout_folder());
        }

        for folder in named {
            if let Some(reason) = problem(access, folder) {
                self.other_folders.entry(folder.clone()).or_insert(reason);
            }
        }
    }

    // Returns `result` if both `folder` and the layout's folder could be read.
    // If either folder could not be read, returns the reason as an error.
    fn result<T>(&self, folder: Option<&Path>, result: ReadResult<T>) -> ReadResult<T> {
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
fn problem(access: &LayoutAccess, folder: &Path) -> Option<ReadError> {
    match access.list(folder) {
        Ok(Some(_)) => None,
        Ok(None) => Some(Arc::new(MissingFolder(folder.to_owned()))),
        Err(error) => Some(Arc::new(error)),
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

/// The places, cars, locomotives, and DCC records of a layout. If one type of
/// record cannot be read, the layout keeps the last good copy.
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
    /// Sets up a layout without reading it. Call [`refresh`](Self::refresh) to
    /// read the layout.
    pub fn new(storage: Box<dyn EquipmentStorage>, access: LayoutAccess) -> Self {
        OpenLayout {
            storage,
            access,
            places: LastGoodCopy::default(),
            cars: LastGoodCopy::default(),
            locomotives: LastGoodCopy::default(),
            dcc: LastGoodCopy::default(),
        }
    }

    /// Reads the records once. If one type of record cannot be read, that type
    /// gets an error. If the layout's folder cannot be read, every type gets an
    /// error.
    // TODO: Save that the layout had cars or locomotives. After a restart, a
    // drive that is not connected can look like a layout without any files.
    pub fn refresh(&mut self) {
        // At first, the storage module can open only the folder that the person
        // opened. It reads the settings there and names the layout's other
        // folders. Then it can open those folders too.
        self.access.set_other_folders(vec![]);
        let folders = self.storage.folders(&OpenedFiles(&self.access));
        let named = named_folders(&folders);
        self.access
            .set_other_folders(named.iter().cloned().collect());

        let mut failed = FailedFolders::default();
        failed.check(&self.access, &named);
        // TODO: Save the size and modification time of each file. If both are
        // the same at the next read, skip the file. A large layout on a network
        // drive can take a long time to read.
        let results = self.storage.read(&OpenedFiles(&self.access));
        failed.check(&self.access, &named);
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
    /// settings yet. Returns `None` until the places, cars, and locomotives are
    /// read. Until the DCC records are read, it lists only equipment records.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Option<Vec<InventoryItem>> {
        let records = InventoryRecords {
            places: self.places.contents()?.clone(),
            cars: self.cars.contents()?.clone(),
            locomotives: self.locomotives.contents()?.clone(),
            dcc: self.dcc.contents().cloned(),
            dcc_was_read: self.dcc_was_read(),
        };
        Some(records.items(settings))
    }

    /// Lists the parts of the layout that the last refresh could not read. If
    /// one problem kept the server from reading any records, the list has only
    /// [`LayoutPart::Folder`].
    pub fn unreadable_parts(&self) -> Vec<LayoutPart> {
        let errors = self.errors();
        // If a drive is unplugged, each type of record has a separate error,
        // and all the errors have the same text. If the texts match, we list
        // only the folder.
        let [first, others @ ..] = errors.map(|(_, error)| error.map(ToString::to_string));

        if first.is_some() && others.iter().all(|other| *other == first) {
            return vec![LayoutPart::Folder];
        }

        let unreadable = errors.into_iter().filter(|(_, error)| error.is_some());
        unreadable.map(|(part, _)| part).collect()
    }

    // For each type of record, returns the error from the last refresh. If the
    // refresh could read the records of that type, the error is `None`.
    pub(crate) fn errors(&self) -> [(LayoutPart, Option<&ReadError>); 4] {
        [
            (LayoutPart::Places, self.places.error()),
            (LayoutPart::Cars, self.cars.error()),
            (LayoutPart::Locomotives, self.locomotives.error()),
            (LayoutPart::DccRecords, self.dcc.error()),
        ]
    }

    // Call this only after a refresh. Returns true if the last refresh read the
    // DCC records without an error. If the file is missing, returns false. Some
    // cars and locomotives have a saved link to a DCC record. The caller uses
    // this answer only for those.
    fn dcc_was_read(&self) -> bool {
        !self.dcc.has_no_file() && self.dcc.error().is_none()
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
