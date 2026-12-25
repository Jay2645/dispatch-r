//! Makes the temporary names of a save and recognizes them.

use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;

/// The mark of a new file. Its temporary name ends with this.
pub(crate) const NEW: &str = "dispatch-r-new";
/// The mark of an old file. Its temporary name ends with this.
pub(crate) const OLD: &str = "dispatch-r-old";
/// The mark of a file that a save removed from the extras. Its temporary name
/// ends with this. `put_extras_back` never gives such a file its name back.
pub(crate) const REMOVED: &str = "dispatch-r-removed";

/// The mark of a note that `end_save` renamed.
pub(crate) const ENDED: &str = "dispatch-r-ended";

/// Adds the ID of the save and then `mark` to a file's name. `mark` has to be
/// last, because a home program may look at the end of a name to decide whether
/// the file belongs to it.
pub(crate) fn temporary_name(path: &Path, id: PermanentId, mark: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".{id}.{mark}"));
    name.into()
}

pub(crate) fn is_temporary(path: &Path) -> bool {
    mark_of(path).is_some()
}

fn mark_of(path: &Path) -> Option<&'static str> {
    let end = path.extension()?;
    [NEW, OLD, REMOVED, ENDED]
        .into_iter()
        .find(|mark| end == *mark)
}

/// The parts of a temporary name.
pub(crate) struct TemporaryName {
    pub(crate) path: PathBuf,
    /// The real name of the file.
    pub(crate) name: PathBuf,
    pub(crate) id: PermanentId,
    pub(crate) mark: &'static str,
}

impl TemporaryName {
    /// Takes a file name that was found in a folder and splits the name into
    /// its parts. If [`temporary_name`] could not have made the name, the
    /// result is `None`. Such a file may belong to a person.
    pub(crate) fn parse(path: &Path) -> Option<Self> {
        let mark = mark_of(path)?;
        let without_mark = path.with_extension("");
        let id = without_mark.extension()?.to_str()?.parse().ok()?;
        let name = without_mark.with_extension("");

        // A name such as `...2222222222222.dispatch-r-old` would give `..` as
        // the real name. `.` and `..` stand for folders.
        let is_file = name.file_name().is_some() && name.parent() == path.parent();

        if !is_file || is_temporary(&name) {
            return None;
        }

        Some(Self {
            path: path.to_owned(),
            name,
            id,
            mark,
        })
    }
}
