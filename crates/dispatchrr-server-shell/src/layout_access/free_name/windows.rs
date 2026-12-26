//! Moves a file on Windows.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tempfile::TempPath;

/// Always returns `false`, because Windows cannot swap two files.
#[expect(
    clippy::unnecessary_wraps,
    reason = "on Linux and macOS, a swap can fail"
)]
pub(in crate::layout_access) fn exchange(_one: &Path, _other: &Path) -> io::Result<bool> {
    Ok(false)
}

/// Moves a file. If another file has the new name, this function gives an
/// error.
pub(in crate::layout_access) fn move_to_free_name(from: &Path, to: &Path) -> io::Result<()> {
    let mut file = TempPath::try_from_path(long_path(from)?)?;
    // If a move fails, tempfile normally deletes the file. This line keeps it.
    file.disable_cleanup(true);
    file.persist_noclobber(long_path(to)?)
        .map_err(|error| error.error)
}

// Windows normally refuses a path of 260 characters or more. It accepts a
// longer path that starts with `\\?\`, and `canonicalize` returns such a path.
// The file may not exist yet, so only its folder can go through `canonicalize`.
fn long_path(file: &Path) -> io::Result<PathBuf> {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return Err(io::ErrorKind::InvalidInput.into());
    };

    Ok(fs::canonicalize(folder)?.join(name))
}
