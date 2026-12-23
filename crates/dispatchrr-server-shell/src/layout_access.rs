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
use std::{fmt, fs, io, path};

use crate::network_share::{NetworkShare, PathTarget};

// A link can point to another link. Linux follows at most this many links.
const MOST_LINKS: usize = 40;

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
        let Some(found) = self.find(file)? else {
            return Ok(None);
        };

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
        let Some(found) = self.find(folder)? else {
            return Ok(None);
        };

        let entries = if_present(fs::read_dir(found)).map_err(|error| unreadable(folder, error))?;

        let Some(entries) = entries else {
            return Ok(None);
        };

        let paths = entries.map(|entry| Ok(folder.join(entry?.file_name())));
        let paths: io::Result<_> = paths.collect();
        paths.map(Some).map_err(|error| unreadable(folder, error))
    }

    // Returns the path with every link replaced, or `None` if part of the path
    // is missing.
    fn find(&self, path: &Path) -> Result<Option<PathBuf>, AccessError> {
        let mut folders = self.other_folders.iter().chain([&self.layout_folder]);

        if !folders.any(|folder| is_inside(folder, path)) {
            return Err(AccessError::Outside(path.to_owned()));
        }

        follow_links(path, |target| self.check_network(path, target))
    }

    // A person already chose to open the layout's folder. Do not ask them to
    // approve the share that the folder is on.
    fn check_network(&self, asked: &Path, target: &Path) -> Result<(), AccessError> {
        if is_inside(&self.layout_folder, target) {
            return Ok(());
        }

        let checked = check_local(asked, target);

        let Err(AccessError::NotApproved(_, Some(share))) = &checked else {
            return checked;
        };

        let is_allowed = self.approved.contains(share) || self.own_share().as_ref() == Some(share);
        if is_allowed { Ok(()) } else { checked }
    }

    // The layout's folder can be a link to a share. This function follows links
    // until it reaches a share. It stops before opening anything on the share.
    fn own_share(&self) -> Option<NetworkShare> {
        let folder = &self.layout_folder;

        match follow_links(folder, |target| check_local(folder, target)) {
            Err(AccessError::NotApproved(_, share)) => share,
            _ => None,
        }
    }
}

fn check_local(asked: &Path, target: &Path) -> Result<(), AccessError> {
    let share = match PathTarget::of(target) {
        PathTarget::Local => return Ok(()),
        PathTarget::Network(share) => Some(share),
        PathTarget::Unknown => None,
    };

    Err(AccessError::NotApproved(asked.to_owned(), share))
}

// A path can start in an allowed folder and then use `..` to leave it. Windows
// can drop dots and spaces at the end of a name, so it may read a name such as
// `.. ` as `..`. In a path that starts with `\\?\`, a name can have a `/` in
// it. Adding such a name to another path would split the name in two.
fn is_inside(folder: &Path, path: &Path) -> bool {
    path.strip_prefix(folder).is_ok_and(|rest| {
        let mut parts = rest.components();
        parts.all(|part| matches!(part, Component::Normal(name) if is_plain_name(name)))
    })
}

fn is_plain_name(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    !name.trim_matches(['.', ' ']).is_empty() && !name.contains('/')
}

// Calls `check` on the path before opening anything. Then follows one link at a
// time, and checks where each link leads. Returns `None` if part of the path is
// missing.
fn follow_links(
    path: &Path,
    check: impl Fn(&Path) -> Result<(), AccessError>,
) -> Result<Option<PathBuf>, AccessError> {
    let mut next = path.to_owned();

    for _ in 0..=MOST_LINKS {
        check(&next)?;
        // Windows reads `layouts\..\cars` as `cars` before it opens anything.
        // On Windows, this call does the same.
        next = path::absolute(&next).map_err(|error| unreadable(path, error))?;
        // Windows adds the current drive or share to a path such as `\cars`.
        // The share can be on another computer.
        check(&next)?;

        // If `cars.txt` is a link, Windows can report that `cars.txt:a` is
        // missing. Opening that path would still follow the link.
        let link = if_present(follow_first_link(&next)).map_err(|error| unreadable(path, error))?;

        match link {
            None => return Ok(None),
            Some(None) => return Ok(Some(next)),
            Some(Some(target)) => next = target,
        }
    }

    Err(unreadable(path, io::Error::other("too many links")))
}

// Replaces the first link in the path with its target, without opening the
// target. Returns `None` if the path has no links.
fn follow_first_link(path: &Path) -> io::Result<Option<PathBuf>> {
    // Remove a slash at the end of the path. With the slash, Linux would follow
    // a link at the end.
    let path = path.components().as_path();
    let mut parts: Vec<_> = path.ancestors().collect();
    parts.reverse();

    for part in parts {
        // A path such as `shelf/..` has no file name to look up. The loop has
        // already checked `shelf` for a link.
        if part.file_name().is_none() || !fs::symlink_metadata(part)?.is_symlink() {
            continue;
        }

        let target = fs::read_link(part)?;

        if leads_to_server_drive(part, &target) {
            let message = format!(
                "a link leads to {}, perhaps on another computer",
                target.display()
            );
            return Err(io::Error::other(message));
        }

        let target = part.parent().unwrap_or(part).join(target);
        let rest = path.strip_prefix(part).map_err(io::Error::other)?;

        if rest.as_os_str().is_empty() {
            return Ok(Some(target));
        }

        // After the link, the path can continue with a name such as
        // `j::$INDEX_ALLOCATION`. If we used `join`, it would read that name as
        // a path on drive J and drop the target of the link.
        let mut joined = target.join("").into_os_string();
        joined.push(rest);
        return Ok(Some(joined.into()));
    }

    Ok(None)
}

// On a share, a link to `D:\Shelf` can lead to drive D of the other computer.
// If we followed the link, we would open drive D of this computer.
//
// TODO: Find out if the link is on a mapped drive. For now, we treat a mapped
// drive such as `Z:` as a folder on this computer.
fn leads_to_server_drive(link: &Path, target: &Path) -> bool {
    let text = target.to_string_lossy();
    let is_full = text.starts_with(r"\\") || text.get(1..2) == Some(":");
    let is_on_share = matches!(PathTarget::of(link), PathTarget::Network(_));
    is_on_share && is_full && PathTarget::of(target) == PathTarget::Local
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
