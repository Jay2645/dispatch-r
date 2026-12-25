//! Sometimes the records of a layout cannot be read. The drive may not be
//! connected, or another program may be saving a file. This module keeps the
//! records from the last good read until they can be read again.

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

type Reason = Arc<dyn Error + Send + Sync>;

/// Keeps one type of record from the last read that worked. Before the first
/// read, there are no records and no error.
#[derive(Debug, Default)]
pub struct LastGoodCopy<T> {
    folder: Option<PathBuf>,
    contents: Contents<T>,
    error: Option<Reason>,
}

#[derive(Debug, Default)]
enum Contents<T> {
    #[default]
    NotRead,
    /// The read worked, but the layout has no file for this type of record. The
    /// value is an empty list.
    NotThere(T),
    Read(T),
}

/// The records used to be in this folder, but now they are gone. The file may
/// have been deleted or moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoLongerThere(pub PathBuf);

/// The storage module could not find the folder that holds the records. The
/// layout's settings may be missing or damaged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownFolder;

impl<T: Default> LastGoodCopy<T> {
    /// Keeps the records from a storage module. If `folder` is different than
    /// before, we first drop the old records. Pass `None` if the module could
    /// not find the folder.
    pub fn update(&mut self, folder: Option<&Path>, result: Result<Option<T>, Reason>) {
        if let Some(folder) = folder {
            let known = self.folder.as_deref();

            if known.is_some_and(|known| known != folder) {
                *self = Self::default();
            }
        }

        let records = match result {
            Err(reason) => return self.fail(reason),
            Ok(records) => records,
        };

        let Some(records) = records else {
            return self.update_without_records(folder);
        };

        self.contents = Contents::Read(records);
        self.folder = folder.map(Path::to_owned);
        self.error = None;
    }

    // Call this if a read finds no records. We report an error if the layout
    // had records before, or if the storage module could not find their folder.
    fn update_without_records(&mut self, folder: Option<&Path>) {
        let Some(folder) = folder else {
            return self.fail(Arc::new(UnknownFolder));
        };

        if self.was_read() {
            return self.fail(Arc::new(NoLongerThere(folder.to_owned())));
        }

        self.contents = Contents::NotThere(T::default());
        self.error = None;
    }

    /// Returns the records from the last good read. Returns an empty list if
    /// the layout has no file for the records. Returns `None` if nothing was
    /// read yet, or if a read failed and there are no older records.
    pub fn contents(&self) -> Option<&T> {
        match &self.contents {
            Contents::NotRead => None,
            Contents::NotThere(contents) | Contents::Read(contents) => Some(contents),
        }
    }

    /// True if the last read worked, but the layout has no file for this type
    /// of record. Then [`contents`](Self::contents) is an empty list.
    pub fn has_no_file(&self) -> bool {
        matches!(self.contents, Contents::NotThere(_))
    }

    /// The reason the last read failed, or `None` if it worked.
    pub fn error(&self) -> Option<&Reason> {
        self.error.as_ref()
    }

    // If the last read found nothing, we kept an empty list. Someone may have
    // added records since then. We drop the empty list because it could hide
    // the new records.
    fn fail(&mut self, error: Reason) {
        if !self.was_read() {
            self.contents = Contents::NotRead;
        }

        self.error = Some(error);
    }

    fn was_read(&self) -> bool {
        matches!(self.contents, Contents::Read(_))
    }
}

impl fmt::Display for NoLongerThere {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} no longer has these records", self.0.display())
    }
}

impl Error for NoLongerThere {}

impl fmt::Display for UnknownFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the storage module cannot find the folder for these records"
        )
    }
}

impl Error for UnknownFolder {}
