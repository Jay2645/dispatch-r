//! Opens the files of a layout for a storage module. It opens a file only if
//! the file is in one of the layout's folders. A folder on another computer
//! also needs the approval of a person. This module never writes.
//!
//! We check each path ourselves because a layout can have a link to any folder
//! on this computer. The [cap-std](https://github.com/bytecodealliance/cap-std)
//! crate refuses a link to an absolute path. The
//! [strict-path](https://github.com/DK26/strict-path-rs) crate follows a link
//! before checking it, and that can contact another computer.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::{fmt, fs, io};

use crate::network_share::{NetworkShare, PathTarget};

/// The folders of a layout that may be opened.
#[derive(Debug, Clone)]
pub struct LayoutAccess {
    layout_folder: PathBuf,
    other_folders: Vec<PathBuf>,
    approved: Vec<NetworkShare>,
}

/// Why a file or folder was not opened.
#[derive(Debug)]
pub enum AccessError {
    /// This path is in none of the layout's folders.
    Outside(PathBuf),
    /// This path leads to another computer, and nobody has approved the share.
    /// Some paths do not show which share they lead to. For those, the share is
    /// `None`, and nobody can approve the path.
    NotApproved(PathBuf, Option<NetworkShare>),
    /// This file or folder could not be read.
    Unreadable(PathBuf, io::Error),
}

impl LayoutAccess {
    /// Allows the folder that the person opened. `approved` has the shares that
    /// a person approved on this computer. Never take these from the layout,
    /// because the layout can come from a stranger.
    pub fn new(layout_folder: PathBuf, approved: Vec<NetworkShare>) -> Self {
        Self {
            layout_folder,
            other_folders: Vec::new(),
            approved,
        }
    }

    /// The folder that the person opened.
    pub fn layout_folder(&self) -> &Path {
        &self.layout_folder
    }

    /// Allows these folders along with the folder that the person opened. The
    /// folders from an earlier call are no longer allowed.
    pub fn set_other_folders(&mut self, folders: Vec<PathBuf>) {
        self.other_folders = folders;
    }

    /// Reads a whole file. Returns `None` if there is no such file.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file may not be opened or cannot be
    /// read.
    pub fn read(&self, file: &Path) -> Result<Option<Vec<u8>>, AccessError> {
        let found = self.find(file)?;
        if_present(fs::read(found)).map_err(|error| unreadable(file, error))
    }

    /// Lists the path of every file and folder directly inside a folder.
    /// Returns `None` if there is no such folder.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the folder may not be opened or cannot be
    /// read.
    pub fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, AccessError> {
        let found = self.find(folder)?;
        let entries = if_present(fs::read_dir(found)).map_err(|error| unreadable(folder, error))?;

        let Some(entries) = entries else {
            return Ok(None);
        };

        let paths = entries.map(|entry| Ok(folder.join(entry?.file_name())));
        let paths: io::Result<_> = paths.collect();
        paths.map(Some).map_err(|error| unreadable(folder, error))
    }

    // TODO: Check where a link leads before following it. A link in the
    // layout's folder can lead to another computer.
    fn find(&self, path: &Path) -> Result<PathBuf, AccessError> {
        let mut folders = self.other_folders.iter().chain([&self.layout_folder]);

        if !folders.any(|folder| is_inside(folder, path)) {
            return Err(AccessError::Outside(path.to_owned()));
        }

        self.check_network(path)?;
        Ok(path.to_owned())
    }

    // A person already chose to open the layout's folder. Do not ask them to
    // approve the share that the folder is on.
    fn check_network(&self, path: &Path) -> Result<(), AccessError> {
        if is_inside(&self.layout_folder, path) {
            return Ok(());
        }

        let share = match PathTarget::of(path) {
            PathTarget::Local => return Ok(()),
            PathTarget::Network(share) => share,
            PathTarget::Unknown => return Err(AccessError::NotApproved(path.to_owned(), None)),
        };

        let own_share = PathTarget::of(&self.layout_folder) == PathTarget::Network(share.clone());

        if own_share || self.approved.contains(&share) {
            return Ok(());
        }

        Err(AccessError::NotApproved(path.to_owned(), Some(share)))
    }
}

// A path can start in an allowed folder and then use `..` to leave it. Windows
// can drop dots and spaces at the end of a name, so it may read a name such as
// `.. ` as `..`.
fn is_inside(folder: &Path, path: &Path) -> bool {
    path.strip_prefix(folder).is_ok_and(|rest| {
        let mut parts = rest.components();
        parts.all(|part| matches!(part, Component::Normal(name) if !is_only_dots(name)))
    })
}

fn is_only_dots(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name.trim_matches(['.', ' ']).is_empty()
}

fn if_present<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn unreadable(path: &Path, error: io::Error) -> AccessError {
    AccessError::Unreadable(path.to_owned(), error)
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessError::Outside(path) => {
                write!(f, "{} is outside the layout's folders", path.display())
            }
            AccessError::NotApproved(path, Some(share)) => write!(
                f,
                "{}: the network folder {share} has not been approved",
                path.display()
            ),
            AccessError::NotApproved(path, None) => write!(
                f,
                "{} may lead to another computer, and it cannot be approved",
                path.display()
            ),
            AccessError::Unreadable(path, error) => {
                write!(f, "{} could not be read: {error}", path.display())
            }
        }
    }
}

impl Error for AccessError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AccessError::Outside(_) | AccessError::NotApproved(..) => None,
            AccessError::Unreadable(_, error) => Some(error),
        }
    }
}
