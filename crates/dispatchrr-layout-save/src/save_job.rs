//! The files that one save has to change.

use std::path::PathBuf;

use dispatchrr_core::PermanentId;

use crate::{FileFingerprint, UsedPath};

/// Everything that one save changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveJob {
    /// Use a new ID for each save. The ID is part of every temporary name of
    /// the save. A save that reuses an ID can remove the files of the earlier
    /// save.
    pub id: PermanentId,
    /// The files and folders that Dispatch-R read to prepare the change.
    pub used: Vec<UsedPath>,
    /// The save changes the files in the order of this list. Put the change log
    /// last. Then the other files are already changed when the log lists the
    /// change. [`end_save`](crate::end_save) takes the last file for the log.
    pub steps: Vec<SaveStep>,
    /// The changes that the caller is saving. The caller decides how to write
    /// them down. If a save stops partway, its note still holds them.
    pub changes: serde_json::Value,
}

/// One file that a save creates, replaces, or removes. The save's note writes a
/// relative path with `/`. With a path relative to the layout's folder, the
/// note still works when another computer opens the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveStep {
    /// The file's path.
    pub path: PathBuf,
    /// The old file. If the save creates the file, the old file is `None`.
    pub old: Option<OldFile>,
    /// The new contents. If the save removes the file, the contents are `None`.
    pub new: Option<Vec<u8>>,
}

/// The file that a save replaces or removes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OldFile {
    /// The fingerprint that the file had when Dispatch-R read it.
    pub fingerprint: FileFingerprint,
    /// Where the copy of the old file goes. There must not be a file at this
    /// path yet.
    pub copy: PathBuf,
    /// True if the old file stays under its temporary name after the save. Set
    /// this for each file that a home program could still be writing.
    pub is_kept: bool,
}
