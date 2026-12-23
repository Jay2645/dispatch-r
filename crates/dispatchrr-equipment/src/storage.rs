//! A storage module reads the layouts of one model railroad program. The types
//! here connect Dispatch-R to a storage module for equipment and places. The
//! rules are in `docs/architecture/0006-reading-and-saving-a-layout.md`.
//!
//! A storage module can name a folder without checking that the folder exists.
//! Dispatch-R checks each folder. If one is missing, its drive may not be
//! connected. While a folder is missing, Dispatch-R keeps using the records it
//! already has.
//!
//! A storage module can only read for now. Any release can still change these
//! types.

use std::error::Error;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{DccRecord, EquipmentRecord, Place};

/// The reason that something cannot be read now. Several types of records can
/// have the same reason, such as a drive that is not connected.
pub type Reason = Arc<dyn Error + Send + Sync>;

/// The answer is `Ok(None)` if there is nothing to read, such as a file that
/// does not exist. If something is there but cannot be read now, the answer is
/// `Err` with the reason.
pub type Answer<T> = Result<Option<T>, Reason>;

/// Reads a layout from the files of one model railroad program.
pub trait EquipmentStorage: Debug + Send + Sync {
    /// Finds the folders that hold the layout's records. In this function,
    /// `files` can open only the layout's folder. In [`read`](Self::read),
    /// `files` can also open the folders that this function returns.
    fn folders(&self, files: &dyn LayoutFiles) -> EquipmentFolders;

    /// Reads all four types of records. If one type cannot be read, still read
    /// the others. Dispatch-R keeps the last good copy of each type, so a
    /// storage module does not need one.
    fn read(&self, files: &dyn LayoutFiles) -> EquipmentAnswers;
}

/// Opens a layout's files for a storage module. Every error message has the
/// path in it. The storage module must return each error unchanged. Dispatch-R
/// checks the error to find out if a person must approve a network share.
pub trait LayoutFiles {
    /// The folder that the person opened.
    fn layout_folder(&self) -> &Path;

    /// Reads a whole file. An empty file gives empty contents.
    ///
    /// # Errors
    ///
    /// Returns the reason if the file is there but cannot be read, or if it is
    /// outside the layout's folders.
    fn read(&self, file: &Path) -> Answer<Vec<u8>>;

    /// Lists the path of every file and folder directly inside a folder.
    ///
    /// # Errors
    ///
    /// Returns the reason if the folder is there but cannot be read, or if it
    /// is outside the layout's folders.
    fn list(&self, folder: &Path) -> Answer<Vec<PathBuf>>;
}

/// Names the folder for each type of record. Use `None` if you cannot find the
/// folder now. If you name a different folder than before, Dispatch-R drops the
/// records from the earlier folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EquipmentFolders {
    /// The folder for the places.
    pub places: Option<PathBuf>,
    /// The folder for the cars.
    pub cars: Option<PathBuf>,
    /// The folder for the equipment records of the locomotives.
    pub locomotives: Option<PathBuf>,
    /// The folder for the DCC records of the cars and locomotives.
    pub dcc: Option<PathBuf>,
}

/// If the program never stores a type of record, give an empty list. If the
/// file for a type is missing, give `Ok(None)`. If some records cannot be read,
/// give the reason instead of a list.
#[derive(Debug, Clone)]
pub struct EquipmentAnswers {
    /// Every place where cars and locomotives can be.
    pub places: Answer<Vec<Place>>,
    /// Every car, including cabooses and passenger cars.
    pub cars: Answer<Vec<EquipmentRecord>>,
    /// The equipment records of the locomotives.
    pub locomotives: Answer<Vec<EquipmentRecord>>,
    /// The DCC records of the cars and locomotives.
    pub dcc: Answer<Vec<DccRecord>>,
}
