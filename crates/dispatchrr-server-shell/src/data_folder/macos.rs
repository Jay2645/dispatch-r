//! macOS marks each file system that is on this computer.

use std::io;
use std::path::Path;

use super::DataFolderPlace;

// The header file `sys/mount.h` of macOS has this number under the name
// `MNT_LOCAL`.
const ON_THIS_COMPUTER: u32 = 0x1000;

pub fn place_of(folder: &Path) -> io::Result<DataFolderPlace> {
    let marks = rustix::fs::statfs(folder)?.f_flags;

    if marks & ON_THIS_COMPUTER == 0 {
        return Ok(DataFolderPlace::NetworkShare);
    }

    Ok(DataFolderPlace::ThisComputer)
}
