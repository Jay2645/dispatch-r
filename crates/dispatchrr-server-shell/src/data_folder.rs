//! Warns a person if the data folder is on another computer. If the network
//! fails while SQLite saves a change, the database can be damaged
//! (<https://www.sqlite.org/useovernet.html>).

use std::io;
use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as system;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as system;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

/// The place where a data folder is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataFolderPlace {
    /// The folder is on a disk of this computer.
    ThisComputer,
    /// The folder is on another computer.
    NetworkShare,
    /// The operating system does not show where the folder is.
    Unknown,
}

impl DataFolderPlace {
    /// Asks the operating system where the folder is.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder cannot be opened.
    pub fn of(folder: &Path) -> io::Result<Self> {
        system::place_of(folder)
    }
}

/// Returns a warning if the data folder is on another computer. Returns another
/// warning if nobody can tell where the folder is.
pub fn data_folder_warning(folder: &Path, place: io::Result<DataFolderPlace>) -> Option<String> {
    let reason = match place {
        Ok(DataFolderPlace::ThisComputer) => return None,
        Ok(DataFolderPlace::NetworkShare) => return Some(network_share_warning(folder)),
        Ok(DataFolderPlace::Unknown) => {
            "the operating system does not show where the files are".to_owned()
        }
        Err(error) => error.to_string(),
    };

    Some(format!(
        "Dispatch-R cannot tell if {} is on this computer: {reason}. If that folder is on another \
         computer, changes can be lost.",
        folder.display()
    ))
}

fn network_share_warning(folder: &Path) -> String {
    format!(
        "Dispatch-R keeps its data in {}, and that folder is on a network share. If the connection \
         or the file server fails while Dispatch-R saves, changes can be lost. Close Dispatch-R, \
         and move the folder and the files in it to a disk of this computer. Then start Dispatch-R \
         with the new path. If Dispatch-R runs in a container, change the folder that the \
         container mounts at this path. Anyone who can open the folder can control Dispatch-R. \
         Never run two copies of Dispatch-R with the same data folder.",
        folder.display()
    )
}
