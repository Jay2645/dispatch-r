//! A storage module asks Dispatch-R for the files that it needs. This code
//! opens a file only if it is in one of the layout's folders. If the file is on
//! a network share, a person must approve the share first. If a person opens
//! the layout `\\server\club\layout`, the share `\\server\club` needs no
//! approval.
//!
//! A layout can have a link to any folder on this computer, and that link
//! should work. We do not use the
//! [cap-std](https://github.com/bytecodealliance/cap-std) crate because it
//! refuses a link to an absolute path.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::{fmt, fs, io};

use crate::network_share::{NetworkShare, PathTarget};

/// Opens files only in the folders that a layout may use.
#[derive(Debug, Clone)]
pub struct LayoutAccess {
    layout_folder: PathBuf,
    other_folders: Vec<PathBuf>,
    approved: Vec<NetworkShare>,
}

/// Why a file or folder was not opened.
#[derive(Debug)]
pub enum AccessError {
    /// This path is outside the layout's folders.
    Outside(PathBuf),
    /// This path leads to another computer, and nobody has approved the share.
    /// If the path does not show which share it leads to, the share is `None`.
    /// A person cannot approve a share that Dispatch-R cannot name.
    NotApproved(PathBuf, Option<NetworkShare>),
    /// This file or folder could not be read.
    Unreadable(PathBuf, io::Error),
}

impl LayoutAccess {
    /// At first, the layout may use only the folder that the person opened.
    /// `approved` has the shares that a person approved on this computer. Never
    /// take these from the layout, because the layout can come from a stranger.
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

    /// Sets the other folders that the layout may use. If you call this again,
    /// the new folders replace the old ones.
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

// A path can start in an allowed folder and then use `..` to leave it. On
// Windows, a name made of two dots and a space can also mean `..`.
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
                "{} was not opened because we cannot tell which network share it leads to",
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
