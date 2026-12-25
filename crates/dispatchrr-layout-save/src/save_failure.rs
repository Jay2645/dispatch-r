//! The types that report how a save of several files ended. See section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! save.

use std::path::PathBuf;

use crate::{CheckFailure, Outcome};

/// Lists the temporary files and notes that could not be removed. Each entry
/// has the reason.
pub type LeftBehind<E> = Vec<(PathBuf, E)>;

/// A save that failed.
#[derive(Debug)]
pub struct SaveFailure<E> {
    /// Why the save failed.
    pub reason: FailureReason<E>,
    /// If the save stopped partway, this is how many files it had already
    /// changed, and the note and the temporary files are still on the disk. If
    /// this is `None`, the save did not change any file of the layout.
    pub stopped_after: Option<usize>,
    /// The files that could not be removed after the save failed.
    pub left_behind: LeftBehind<E>,
}

/// Why a save failed. `E` is the caller's error type.
#[derive(Debug)]
pub enum FailureReason<E> {
    /// A file or folder changed or could not be read.
    Check(CheckFailure<E>),
    /// An earlier save did not finish. Its note is still there.
    EarlierSaveUnfinished,
    /// The note could not be written as JSON.
    Note(serde_json::Error),
    /// The file with this temporary name could not be written. It holds a new
    /// file, a copy of an old file, or the note.
    NotWritten(PathBuf, E),
    /// The file with this name could not be put in place or removed.
    NotInPlace(PathBuf, Outcome<E>),
}
