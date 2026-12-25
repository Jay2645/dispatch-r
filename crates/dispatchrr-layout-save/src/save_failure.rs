//! The types that report how a save of several files ended. See section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! save.

use std::path::PathBuf;

use crate::{CheckFailure, Outcome};

/// Lists the temporary files and notes that could not be cleaned up. Each entry
/// has the reason.
pub type LeftBehind<E> = Vec<(PathBuf, E)>;

/// A save that failed.
#[derive(Debug)]
pub struct SaveFailure<E> {
    /// Why the save failed.
    pub reason: FailureReason<E>,
    /// If a save or `write_file` stopped partway, this is the number of files
    /// that it had finished changing. Its temporary files and any note stay on
    /// the disk. `None` means that it never tried to change a file.
    pub stopped_after: Option<usize>,
    /// The files that could not be cleaned up after the save failed.
    pub left_behind: LeftBehind<E>,
}

/// Why a save failed. `E` is the caller's error type.
#[derive(Debug)]
pub enum FailureReason<E> {
    /// A file or folder changed or could not be read.
    Check(CheckFailure<E>),
    /// An earlier save did not finish. Its note is still there.
    EarlierSaveUnfinished,
    /// The note could not be written or read as JSON.
    Note(serde_json::Error),
    /// The file with this temporary name could not be written. It holds a new
    /// file, a copy of an old file, or the note.
    NotWritten(PathBuf, E),
    /// The new file with this temporary name is missing or half written.
    NewFileIncomplete(PathBuf),
    /// The note has a temporary name for this file that no save gives.
    WrongTemporaryName(PathBuf),
    /// This path is not the name of a note that [`end_save`](crate::end_save)
    /// renamed.
    NotEndedNote(PathBuf),
    /// The note of a stopped save lists this file. The file is outside the
    /// folders of the extras that the caller named.
    OutsideExtras(PathBuf),
    /// Dispatch-R could not delete this old file of a file that a save removes
    /// from the extras. If the old file stayed, it could bring the removed file
    /// back at the next start.
    OlderFileNotDeleted(PathBuf, E),
    /// The file with this name could not be put in place or removed.
    NotInPlace(PathBuf, Outcome<E>),
}
