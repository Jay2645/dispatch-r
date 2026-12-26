//! Opens and flushes a folder on Windows.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

const ERROR_INVALID_FUNCTION: i32 = 1;
// Older versions of the file server Samba (https://www.samba.org/) give this
// answer to every flush of a folder. See
// https://lists.samba.org/archive/samba-cvs/2018-May/117441.html for the fix.
// Windows also gives this answer if a person may add files in `dispatch-r` but
// not in the folder above it.
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_NOT_SUPPORTED: i32 = 50;
const ERROR_INVALID_PARAMETER: i32 = 87;

// Windows opens a folder only with this flag. See
// https://learn.microsoft.com/windows/win32/fileio/obtaining-a-handle-to-a-directory
// for the flag.
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

// See
// https://learn.microsoft.com/windows/win32/fileio/file-access-rights-constants
// for the value.
const FILE_ADD_FILE: u32 = 0x0002;

/// Opens the folder with the right to add files. Windows needs no other right
/// to flush a folder. Every person who can save files in the folder has this
/// right.
pub(super) fn open_folder(folder: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options
        .access_mode(FILE_ADD_FILE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(folder)
}

/// Returns true if the disk or the share has no way to flush a folder.
pub(super) fn is_unsupported(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(
            ERROR_INVALID_FUNCTION
                | ERROR_ACCESS_DENIED
                | ERROR_NOT_SUPPORTED
                | ERROR_INVALID_PARAMETER
        )
    )
}
