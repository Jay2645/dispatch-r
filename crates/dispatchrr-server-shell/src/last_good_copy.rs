//! While [JMRI](https://www.jmri.org/) is saving a file, the file can be
//! missing, empty, or cut short. This module keeps the contents from the last
//! good read until the file can be read again.
//!
//! See "While JMRI is saving" in `docs/reference/jmri-inventory-files.md`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

/// The contents of a file from the last time it was read without an error.
/// Before the first read, there are no contents and no error.
#[derive(Debug)]
pub struct LastGoodCopy<T> {
    contents: Option<T>,
    error: Option<ReadError>,
}

/// The reason a file could not be read.
#[derive(Debug)]
pub enum ReadError {
    /// This file could not be opened or read. You also get this error when the
    /// file does not exist.
    Unreadable(PathBuf, io::Error),
    /// This file was read, but its contents are not valid.
    Invalid(PathBuf, Box<dyn Error + Send + Sync>),
}

impl<T> LastGoodCopy<T> {
    /// Reads the file once and uses `parse` to turn its bytes into contents. If
    /// that fails, the earlier contents stay and [`error`](Self::error) gives
    /// the reason. To retry, call this again later.
    pub fn read<E>(&mut self, path: &Path, parse: impl FnOnce(&[u8]) -> Result<T, E>)
    where
        E: Into<Box<dyn Error + Send + Sync>>,
    {
        let result = fs::read(path)
            .map_err(|error| ReadError::Unreadable(path.to_owned(), error))
            .and_then(|bytes| {
                parse(&bytes).map_err(|error| ReadError::Invalid(path.to_owned(), error.into()))
            });

        match result {
            Err(error) => self.error = Some(error),
            Ok(contents) => {
                self.contents = Some(contents);
                self.error = None;
            }
        }
    }

    /// The contents from the last good read, or `None` if no read has worked
    /// yet.
    pub fn contents(&self) -> Option<&T> {
        self.contents.as_ref()
    }

    /// The reason the last read failed, or `None` if it worked.
    pub fn error(&self) -> Option<&ReadError> {
        self.error.as_ref()
    }
}

impl<T> Default for LastGoodCopy<T> {
    fn default() -> Self {
        LastGoodCopy {
            contents: None,
            error: None,
        }
    }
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
