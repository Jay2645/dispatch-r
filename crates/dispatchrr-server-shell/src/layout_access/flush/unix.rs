//! Opens and flushes a folder on Linux and macOS.

use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(super) fn open_folder(folder: &Path) -> io::Result<File> {
    File::open(folder)
}

/// Returns true if the disk or the share has no way to flush a folder.
pub(super) fn is_unsupported(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::Unsupported | ErrorKind::InvalidInput
    )
}
