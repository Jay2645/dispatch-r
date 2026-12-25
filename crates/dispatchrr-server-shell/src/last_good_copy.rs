//! While [JMRI](https://www.jmri.org/) is saving a file, the file can be
//! missing, empty, or cut short. This module keeps the contents from the last
//! good read until the file can be read again.
//!
//! See "While JMRI is saving" in `docs/reference/jmri-inventory-files.md`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fmt, fs, io};

type Reason = Arc<dyn Error + Send + Sync>;

/// The contents of a file from the last time it was read without an error.
/// Before the first read, there are no contents and no error.
#[derive(Debug, Default)]
pub struct LastGoodCopy<T> {
    path: PathBuf,
    folder: Option<PathBuf>,
    contents: Contents<T>,
    error: Option<Reason>,
}

#[derive(Debug, Default)]
enum Contents<T> {
    #[default]
    NotRead,
    /// The layout does not have this file. We keep an empty list for it.
    NoFile(T),
    Read(T),
}

/// The reason a file could not be read.
#[derive(Debug)]
pub enum ReadError {
    /// This file could not be opened or read. The file may be missing for a
    /// moment because JMRI is saving it.
    Unreadable(PathBuf, io::Error),
    /// This file was read, but its contents are not valid.
    Invalid(PathBuf, Box<dyn Error + Send + Sync>),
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

        self.contents = Contents::NoFile(T::default());
        self.error = None;
    }

    /// Reads the file once and uses `parse` to get its contents. If that fails,
    /// the earlier contents stay and [`error`](Self::error) gives the reason.
    /// If you pass a different `path`, we drop the old contents first.
    pub fn read<E>(&mut self, path: &Path, parse: impl FnOnce(&[u8]) -> Result<T, E>)
    where
        E: Into<Box<dyn Error + Send + Sync>>,
    {
        if self.path != path {
            *self = LastGoodCopy {
                path: path.to_owned(),
                ..LastGoodCopy::default()
            };
        }

        match self.read_file(parse) {
            Err(error) => self.fail(Arc::new(error)),
            Ok(contents) => {
                self.contents = contents;
                self.error = None;
            }
        }
    }

    fn read_file<E>(
        &self,
        parse: impl FnOnce(&[u8]) -> Result<T, E>,
    ) -> Result<Contents<T>, ReadError>
    where
        E: Into<Box<dyn Error + Send + Sync>>,
    {
        let unreadable = |error| ReadError::Unreadable(self.path.clone(), error);

        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) => {
                if self.was_read() || file_or_backup_exists(&self.path).map_err(unreadable)? {
                    return Err(unreadable(error));
                }

                return Ok(Contents::NoFile(T::default()));
            }
        };

        parse(&bytes)
            .map(Contents::Read)
            .map_err(|error| ReadError::Invalid(self.path.clone(), error.into()))
    }

    /// The contents from the last good read, or `None` if no read has worked
    /// yet. If the layout does not have this file, you get an empty list. If
    /// the next read then fails, you get `None` again.
    pub fn contents(&self) -> Option<&T> {
        match &self.contents {
            Contents::NotRead => None,
            Contents::NoFile(contents) | Contents::Read(contents) => Some(contents),
        }
    }

    /// True if the layout does not have this file. While JMRI is saving the
    /// file, this is false and you may get an [`error`](Self::error).
    pub fn has_no_file(&self) -> bool {
        matches!(self.contents, Contents::NoFile(_))
    }

    /// The reason the last read failed, or `None` if it worked.
    pub fn error(&self) -> Option<&Reason> {
        self.error.as_ref()
    }

    // If the file was missing last time, we kept an empty list. The file may be
    // there now, so we clear that list.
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

// Call this only after a read has failed. During a save, JMRI renames the old
// file to .bak and then writes a new file. We check for the file itself too,
// because JMRI may have written it since the read failed.
fn file_or_backup_exists(path: &Path) -> io::Result<bool> {
    let mut backup = path.as_os_str().to_owned();
    backup.push(".bak");
    Ok(Path::new(&backup).try_exists()? || path.try_exists()?)
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::Unreadable(path, error) => {
                write!(f, "{} could not be read: {error}", path.display())
            }
            ReadError::Invalid(path, error) => {
                write!(f, "{} is not valid: {error}", path.display())
            }
        }
    }
}

impl Error for ReadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReadError::Unreadable(_, error) => Some(error),
            ReadError::Invalid(_, error) => Some(error.as_ref()),
        }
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
