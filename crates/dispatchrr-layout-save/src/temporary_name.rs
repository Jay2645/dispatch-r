//! Makes the temporary names of a save and recognizes them.

use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;

/// The mark of a new file. Its temporary name ends with this.
pub(crate) const NEW: &str = "dispatch-r-new";
/// The mark of an old file. Its temporary name ends with this.
pub(crate) const OLD: &str = "dispatch-r-old";

/// Adds the ID of the save and then `mark` to a file's name. `mark` has to be
/// last, because a home program may look at the end of a name to decide whether
/// the file belongs to it.
pub(crate) fn temporary_name(path: &Path, id: PermanentId, mark: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{id}.{mark}"));
    name.into()
}

pub(crate) fn is_temporary(path: &Path) -> bool {
    path.extension()
        .is_some_and(|mark| mark == NEW || mark == OLD)
}
