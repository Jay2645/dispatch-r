//! Flushes a folder to the disk. The names in the folder then survive a power
//! cut.

use std::io;
use std::path::Path;

#[cfg(test)]
mod tests;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
use unix::{is_unsupported, open_folder};
#[cfg(windows)]
use windows::{is_unsupported, open_folder};

/// Flushes the folder of a file. A power cut before the flush can lose a new
/// file or bring back a removed file.
pub(super) fn flush_folder_of(file: &Path) -> io::Result<()> {
    let folder = file.parent().unwrap_or(file);
    let flushed = open_folder(folder).and_then(|folder| folder.sync_all());
    skip_if_unsupported(flushed)
}

// Some network shares do not let a program flush a folder. Dispatch-R still
// saves there. Section 2 of
// docs/architecture/0007-saving-changes-to-a-layout.md lists what a power cut
// can undo on such a share.
fn skip_if_unsupported(flushed: io::Result<()>) -> io::Result<()> {
    match flushed {
        Err(error) if is_unsupported(&error) => Ok(()),
        result => result,
    }
}
