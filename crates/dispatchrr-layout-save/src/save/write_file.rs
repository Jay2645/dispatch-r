//! Writes one file of the extras when there is nothing else to save.
//!
//! TODO: Remove the in-use mark when Dispatch-R quits. If Dispatch-R leaves the
//! mark behind, another install has to wait to see whether the mark is still
//! changing.

use std::iter::once;
use std::path::Path;

use dispatchrr_core::PermanentId;

use super::{Writer, check_for_a_while};
use crate::save_note::change_with_temporary_names;
use crate::temporary_name::{NEW, temporary_name};
use crate::{FileFingerprint, FileSteps, LeftBehind, SaveFailure, UsedPath};

/// Writes one file of the extras. Do not call it for a file in the note of an
/// unfinished save. `id` is new for each write, `old` is the file's fingerprint
/// now, and `backup` is a free path for a copy of the old file.
///
/// # Errors
///
/// Returns a [`SaveFailure`] if the file no longer matches `old`, or if the
/// file or its backup cannot be written. If the failure's `stopped_after` is
/// `Some`, the write has left its temporary files in the folder.
/// [`put_extras_back`](super::put_extras_back) can use those files to restore a
/// missing file.
pub fn write_file<S: FileSteps>(
    steps: &S,
    path: &Path,
    id: PermanentId,
    old: Option<FileFingerprint>,
    contents: &[u8],
    backup: &Path,
) -> Result<LeftBehind<S::Error>, SaveFailure<S::Error>> {
    let new = Some(FileFingerprint::of(contents));
    let change = change_with_temporary_names(path, id, old, new, false);
    let fail = |reason, stopped_after, left_behind| SaveFailure {
        reason,
        stopped_after,
        left_behind,
    };
    check_for_a_while(steps, &[UsedPath::File(change.name.clone(), old)])
        .map_err(|reason| fail(reason, None, Vec::new()))?;
    let mut writer = Writer::new(steps, id);

    let prepared = writer
        .write_in_full(&change.new_file, contents)
        .and_then(|()| writer.copy_old_file(&change, Some(backup)));

    if let Err(reason) = prepared {
        let new_backup = old.map(|_| temporary_name(backup, id, NEW));
        writer.remove(once(change.new_file).chain(new_backup).collect());
        return Err(fail(reason, None, writer.left_behind));
    }

    if let Err(reason) = writer.put_in_place(&change, old.is_none()) {
        return Err(fail(reason, Some(0), writer.left_behind));
    }

    Ok(writer.left_behind)
}
