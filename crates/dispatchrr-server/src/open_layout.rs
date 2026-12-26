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
    LayoutSettings, Place, ReadError, ReadResult, RecordType,
};
use dispatchrr_equipment_server::InventoryRecords;
use dispatchrr_inventory::{LayoutPart, UnreadablePart};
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
        match self.reason(folder) {
            Some(reason) => Err(Arc::clone(reason)),
            None => result,
        }
    }

    fn reason(&self, folder: Option<&Path>) -> Option<&ReadError> {
        let other = || self.other_folders.get(folder?);
        self.opened_folder.as_ref().or_else(other)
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

// Holds one type of record.
#[derive(Debug, Default)]
struct FileRecords<T> {
    copy: LastGoodCopy<T>,
    // The newest read could not read this file. If the read worked or if we
    // cannot name the file, this is `None`.
    failed_file: Option<PathBuf>,
    // If this is true, two reads in a row could not read the file.
    failed_twice: bool,
}

impl<T: Default> FileRecords<T> {
    fn update(
        &mut self,
        records: RecordType,
        folder: Option<&Path>,
        failed: &FailedFolders,
        result: ReadResult<T>,
        storage: &dyn EquipmentStorage,
    ) {
        self.copy.update(folder, failed.result(folder, result));

        // If the folder is the problem, the file may be fine.
        let folder = folder.filter(|folder| failed.reason(Some(folder)).is_none());
        let error = self.copy.error();
        let file = error.and_then(|error| storage.file_name(records, error));
        let file = folder.zip(file).map(|(folder, file)| folder.join(file));
        self.failed_twice = file.is_some() && file == self.failed_file;
        self.failed_file = file;
    }

    // If the last read failed, returns the problem. Another program may have
    // been saving the file. If the file failed twice in a row, the problem has
    // the file's name.
    fn problem(&self, part: LayoutPart) -> Option<UnreadablePart> {
        self.copy.error()?;
        let file = self.failed_file.as_ref().filter(|_| self.failed_twice);
        let name = file.and_then(|file| file.file_name());

        Some(UnreadablePart {
            part,
            file: name.map(|name| name.to_string_lossy().into_owned()),
            has_older_copy: self.copy.contents().is_some(),
        })
    }
}

/// The places, cars, locomotives, and DCC records of a layout. If one type of
/// record cannot be read, the layout keeps the last good copy.
#[derive(Debug)]
pub struct OpenLayout {
    storage: Box<dyn EquipmentStorage>,
    access: LayoutAccess,
    places: FileRecords<Vec<Place>>,
    cars: FileRecords<Vec<EquipmentRecord>>,
    locomotives: FileRecords<Vec<EquipmentRecord>>,
    dcc: FileRecords<Vec<DccRecord>>,
}

impl OpenLayout {
    /// Sets up a layout without reading it. Call [`refresh`](Self::refresh) to
    /// read the layout.
    pub fn new(storage: Box<dyn EquipmentStorage>, access: LayoutAccess) -> Self {
        OpenLayout {
            storage,
            access,
            places: FileRecords::default(),
            cars: FileRecords::default(),
            locomotives: FileRecords::default(),
            dcc: FileRecords::default(),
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
        let storage = self.storage.as_ref();
        let folder = folders.places.as_deref();
        self.places
            .update(RecordType::Place, folder, &failed, results.places, storage);
        let folder = folders.cars.as_deref();
        self.cars
            .update(RecordType::Car, folder, &failed, results.cars, storage);
        let folder = folders.locomotives.as_deref();
        let locomotives = results.locomotives;
        self.locomotives.update(
            RecordType::Locomotive,
            folder,
            &failed,
            locomotives,
            storage,
        );
        let folder = folders.dcc.as_deref();
        self.dcc
            .update(RecordType::Dcc, folder, &failed, results.dcc, storage);
    }

    /// Lists the cars and locomotives. Pass `None` if nobody has confirmed the
    /// settings yet. Returns `None` until the places, cars, and locomotives are
    /// read. Until the DCC records are read, it lists only equipment records.
    pub fn inventory_items(&self, settings: Option<&LayoutSettings>) -> Option<Vec<InventoryItem>> {
        let records = InventoryRecords {
            places: self.places().contents()?.clone(),
            cars: self.cars().contents()?.clone(),
            locomotives: self.locomotives().contents()?.clone(),
            dcc: self.dcc().contents().cloned(),
            dcc_was_read: self.dcc_was_read(),
        };
        Some(records.items(settings))
    }

    /// Lists the parts of the layout that the last refresh could not read. If
    /// one problem kept the server from reading any records, the list has only
    /// [`LayoutPart::Folder`].
    pub fn unreadable_parts(&self) -> Vec<UnreadablePart> {
        // If a drive is unplugged, each type of record has a separate error,
        // and all the errors have the same text. If the texts match, we list
        // only the folder.
        let [first, others @ ..] = self.errors().map(|error| error.map(ToString::to_string));

        if first.is_some() && others.iter().all(|other| *other == first) {
            let has_older_list = self.places().contents().is_some()
                && self.cars().contents().is_some()
                && self.locomotives().contents().is_some();
            return vec![UnreadablePart {
                part: LayoutPart::Folder,
                file: None,
                has_older_copy: has_older_list,
            }];
        }

        let problems = [
            self.places.problem(LayoutPart::Places),
            self.cars.problem(LayoutPart::Cars),
            self.locomotives.problem(LayoutPart::Locomotives),
            self.dcc.problem(LayoutPart::DccRecords),
        ];
        problems.into_iter().flatten().collect()
    }

    // For each type of record, returns the error from the last refresh. If the
    // refresh could read the records of that type, the error is `None`.
    pub(crate) fn errors(&self) -> [Option<&ReadError>; 4] {
        [
            self.places().error(),
            self.cars().error(),
            self.locomotives().error(),
            self.dcc().error(),
        ]
    }

    // Call this only after a refresh. Returns true if the last refresh read the
    // DCC records without an error. If the file is missing, returns false. Some
    // cars and locomotives have a saved link to a DCC record. The caller uses
    // this answer only for those.
    fn dcc_was_read(&self) -> bool {
        !self.dcc().has_no_file() && self.dcc().error().is_none()
    }

    /// The places on the layout.
    pub fn places(&self) -> &LastGoodCopy<Vec<Place>> {
        &self.places.copy
    }

    /// Every car, including cabooses and passenger cars.
    pub fn cars(&self) -> &LastGoodCopy<Vec<EquipmentRecord>> {
        &self.cars.copy
    }

    /// The equipment records of the locomotives.
    pub fn locomotives(&self) -> &LastGoodCopy<Vec<EquipmentRecord>> {
        &self.locomotives.copy
    }

    /// The DCC records of the cars and locomotives.
    pub fn dcc(&self) -> &LastGoodCopy<Vec<DccRecord>> {
        &self.dcc.copy
    }
}
