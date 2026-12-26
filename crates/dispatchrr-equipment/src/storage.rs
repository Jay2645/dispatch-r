//! A storage module reads the layouts of one model railroad program. Dispatch-R
//! uses these types to get equipment and places from a storage module. The
//! rules for storage modules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`.
//!
//! Dispatch-R reads a layout again and again while the layout is open. If the
//! module names a different folder than last time, Dispatch-R forgets the
//! records from the old folder.

use std::error::Error;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{DccRecord, EquipmentRecord, Place};

// TODO: Move `LayoutFiles`, `ReadError`, and `ReadResult` to a crate of their
// own. The server shell and the code that reads tracks and signals will need
// them too.
//
// TODO: If a module cannot find a folder, let `EquipmentFolders` hold the
// reason. Also pass the folders to `read`. A module then looks for each folder
// only once.
//
// TODO: Add an error type for a file that is being saved. Also add an error
// type for a file with a mistake in it. Dispatch-R can then translate the error
// message into the user's language.
/// The reason that a module could not read a file or folder. If a module cannot
/// read the layout's settings, it returns the same error for the places, cars,
/// locomotives, and DCC records.
pub type ReadError = Arc<dyn Error + Send + Sync>;

/// If the file or folder is missing, the result is `Ok(None)`. If it exists but
/// cannot be read, the result is `Err` with the reason.
pub type ReadResult<T> = Result<Option<T>, ReadError>;

/// Reads a layout from the files of one model railroad program.
pub trait EquipmentStorage: Debug + Send + Sync {
    /// Finds the folders that hold the layout's records. In this function,
    /// `files` can open only the layout's folder. In [`read`](Self::read),
    /// `files` can also open the folders that this function returns.
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders;

    /// Reads the places, cars, locomotives, and DCC records. If one type of
    /// record cannot be read, the module must still read the other types.
    fn read(&self, files: &dyn LayoutFiles) -> EquipmentResults;

    /// Names the file that caused `error`, such as `cars.txt`. If Dispatch-R
    /// could not read the file twice in a row, a person sees this name. If the
    /// module cannot name the file, use `None`.
    fn file_name(&self, records: RecordType, error: &ReadError) -> Option<String>;
}

/// Opens a layout's files for a storage module. If a file cannot be read, the
/// error message includes the file's path. The module must return that error
/// unchanged.
pub trait LayoutFiles {
    /// The folder that the person opened.
    fn layout_folder(&self) -> &Path;

    /// Reads a whole file. Returns `None` if the file does not exist. An empty
    /// file gives an empty `Vec`.
    ///
    /// # Errors
    ///
    /// Fails if the file exists but cannot be read. Also fails if the file is
    /// outside the layout's folders.
    fn read(&self, file: &Path) -> ReadResult<Vec<u8>>;

    /// Lists the path of every file and folder directly inside a folder.
    ///
    /// # Errors
    ///
    /// Fails if the folder exists but cannot be read. Also fails if the folder
    /// is outside the layout's folders.
    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>>;
}

/// The folder for each type of record. If a folder has no records yet, it must
/// still exist. If you cannot find a folder, use `None`. Dispatch-R then keeps
/// the records that it read before.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EquipmentFolders {
    /// The folder for the places.
    pub places: Option<PathBuf>,
    /// The folder for the cars.
    pub cars: Option<PathBuf>,
    /// The folder for the equipment records of the locomotives.
    pub locomotives: Option<PathBuf>,
    /// The folder for the DCC records of the cars and locomotives. If the
    /// program does not save DCC records, use `None` here and an empty list in
    /// [`EquipmentResults`].
    pub dcc: Option<PathBuf>,
}

/// The types of record in a layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordType {
    /// The places on the layout.
    Place,
    /// The equipment records of the cars.
    Car,
    /// The equipment records of the locomotives.
    Locomotive,
    /// The DCC records of the cars and locomotives.
    Dcc,
}

/// The records of a layout. If the file for one type of record is missing, use
/// `Ok(None)`. If it is missing because the program is saving it, use `Err`. If
/// even one record cannot be read, use `Err` for that type.
#[derive(Debug, Clone)]
pub struct EquipmentResults {
    /// Every place on the layout.
    pub places: ReadResult<Vec<Place>>,
    /// Every car, including cabooses and passenger cars.
    pub cars: ReadResult<Vec<EquipmentRecord>>,
    /// The equipment records of the locomotives.
    pub locomotives: ReadResult<Vec<EquipmentRecord>>,
    /// The DCC records of the cars and locomotives. If the program does not
    /// save DCC records, use an empty list.
    pub dcc: ReadResult<Vec<DccRecord>>,
}
