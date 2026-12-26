//! On Windows, a drive letter can stand for a share. The full path of a folder
//! on such a drive has the name of the share.

use std::io;
use std::path::Path;

use super::DataFolderPlace;
use crate::network_share::PathTarget;

pub fn place_of(folder: &Path) -> io::Result<DataFolderPlace> {
    Ok(match PathTarget::of(&folder.canonicalize()?) {
        PathTarget::Local => DataFolderPlace::ThisComputer,
        PathTarget::Network(_) => DataFolderPlace::NetworkShare,
        PathTarget::Unknown => DataFolderPlace::Unknown,
    })
}
