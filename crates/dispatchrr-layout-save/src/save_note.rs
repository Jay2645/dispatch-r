//! The note that a save writes before it changes any of the layout's files.
//!
//! The [path-slash](https://github.com/rhysd/path-slash) crate also writes
//! paths with `/`. On Linux, that crate leaves a path as it is. A test on Linux
//! could not check a call to it, so this module has its own function.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use serde::{Deserialize, Serialize};

use crate::temporary_name::{NEW, OLD, REMOVED, temporary_name};
use crate::{FileChange, FileFingerprint, SaveJob};

/// Lists every file of a save. Also holds the changes that are being saved. The
/// note is saved as JSON. If a save stops partway, the note shows which files
/// are old and which are new.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveNote {
    /// The ID of the save. The temporary names of the note and of the copies
    /// include this ID.
    pub id: PermanentId,
    /// The save changes the files in the order of this list.
    pub files: Vec<NotedFile>,
    /// A copy of [`SaveJob::changes`].
    pub changes: serde_json::Value,
}

/// One file in a [`SaveNote`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotedFile {
    /// The names and the fingerprints of the old file and the new file.
    #[serde(flatten)]
    pub change: FileChange,
    /// Where the copy of the old file goes. If the save creates the file, there
    /// is no copy.
    pub copy: Option<PathBuf>,
    /// True if the old file stays under its temporary name after the save. If
    /// the save creates the file, this is false.
    pub is_kept: bool,
}

impl SaveNote {
    /// Makes the note for a save.
    pub fn of(job: &SaveJob) -> Self {
        let files = job.steps.iter().map(|step| NotedFile {
            change: change_with_temporary_names(
                &step.path,
                job.id,
                step.old.as_ref().map(|old| old.fingerprint),
                step.new.as_deref().map(FileFingerprint::of),
                step.old.as_ref().is_some_and(|old| old.is_kept),
            ),
            copy: step.old.as_ref().map(|old| with_slashes(&old.copy)),
            is_kept: step.old.as_ref().is_some_and(|old| old.is_kept),
        });

        Self {
            id: job.id,
            files: files.collect(),
            changes: job.changes.clone(),
        }
    }
}

/// `is_kept` is true if a home program could still be writing the old file.
pub(crate) fn change_with_temporary_names(
    path: &Path,
    id: PermanentId,
    old: Option<FileFingerprint>,
    new: Option<FileFingerprint>,
    is_kept: bool,
) -> FileChange {
    let name = with_slashes(path);
    let is_removed_from_extras = new.is_none() && !is_kept;
    let kept_mark = if is_removed_from_extras { REMOVED } else { OLD };

    FileChange {
        new_file: temporary_name(&name, id, NEW),
        kept_file: temporary_name(&name, id, kept_mark),
        name,
        old,
        new,
    }
}

/// Writes `/` between the names of a relative path, because Windows and Linux
/// both read `/`. A path that starts at a root stays as it is.
fn with_slashes(path: &Path) -> PathBuf {
    if path.has_root() {
        return path.to_owned();
    }

    let mut written = OsString::new();

    for name in path.components() {
        if !written.is_empty() {
            written.push("/");
        }

        written.push(name);
    }

    written.into()
}
