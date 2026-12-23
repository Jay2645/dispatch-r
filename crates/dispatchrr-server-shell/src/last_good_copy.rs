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
    folder: PathBuf,
    contents: Contents<T>,
    error: Option<Reason>,
}

#[derive(Debug, Default)]
enum Contents<T> {
    #[default]
    NotRead,
    /// The read worked, but the layout had none of these records. The value is
    /// an empty list.
    NotThere(T),
    Read(T),
}

/// The records used to be in this folder, but now they are gone. The file may
/// have been deleted or moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoLongerThere(pub PathBuf);

/// The storage module could not find the folder that holds the records. Someone
/// may have moved or deleted it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownFolder;

impl<T: Default> LastGoodCopy<T> {
    /// Keeps the records from a storage module. `Ok(None)` means the module
    /// found none. `folder` is `None` if the module cannot find the folder for
    /// the records. When `folder` changes, we drop the old records.
    pub fn update(&mut self, folder: Option<&Path>, result: Result<Option<T>, Reason>) {
        if let Some(folder) = folder.filter(|folder| self.folder != *folder) {
            *self = LastGoodCopy {
                folder: folder.to_owned(),
                ..LastGoodCopy::default()
            };
        }

        self.contents = match result {
            Err(reason) => return self.fail(reason),
            Ok(None) if folder.is_none() => return self.fail(Arc::new(UnknownFolder)),
            Ok(None) if self.was_read() => {
                return self.fail(Arc::new(NoLongerThere(self.folder.clone())));
            }
            Ok(None) => Contents::NotThere(T::default()),
            Ok(Some(records)) => Contents::Read(records),
        };
        self.error = None;
    }

    /// Returns the records from the last good read, or `None` before any good
    /// read. If the layout has no file for the records, you get an empty list.
    /// A failed read keeps the records but turns that empty list into `None`.
    pub fn contents(&self) -> Option<&T> {
        match &self.contents {
            Contents::NotRead => None,
            Contents::NotThere(contents) | Contents::Read(contents) => Some(contents),
        }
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
